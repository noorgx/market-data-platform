//! validator (Cloud Run, min 1 instance): pulls trades in batches, applies the rules, writes
//! accepted trades to raw.trades and rejected ones to raw.quarantine with the reason.
//! A batch is acked only after BigQuery accepted it; a failed insert nacks the batch, Pub/Sub
//! redelivers, and after 5 attempts the subscription's dead-letter topic keeps the message.
//! insertId = trade id, and staging dedupes on it again, so redelivery never double counts.
use std::{
    collections::{HashSet, VecDeque},
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::Result;
use axum::{Router, routing::get};
use chrono::Utc;
use gcloud_googleapis::pubsub::v1::DeadLetterPolicy;
use gcloud_pubsub::subscription::SubscriptionConfig;
use market::{
    bigquery::Bq,
    rules::{State, Verdict},
    trade::Trade,
};
use prometheus::{
    HistogramVec, IntCounterVec, TextEncoder, register_histogram_vec, register_int_counter_vec,
};
use serde_json::{Value, json};

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

/// Recently seen trade ids: drops exact repeats before they cost an insert.
struct Seen {
    set: HashSet<String>,
    order: VecDeque<String>,
    cap: usize,
}

impl Seen {
    fn insert(&mut self, id: &str) -> bool {
        if self.set.contains(id) {
            return false;
        }
        self.set.insert(id.to_string());
        self.order.push_back(id.to_string());
        if self.order.len() > self.cap
            && let Some(old) = self.order.pop_front()
        {
            self.set.remove(&old);
        }
        true
    }
}

pub fn trade_row(t: &Trade, flags: &[&str]) -> Value {
    json!({
        "id": t.id, "venue": t.venue, "symbol": t.symbol, "trade_id": t.trade_id,
        "price": t.price, "size": t.size, "side": t.side,
        "traded_at": t.traded_at.to_rfc3339(), "received_at": t.received_at.to_rfc3339(),
        "ingested_at": Utc::now().to_rfc3339(), "flags": flags,
    })
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().json().init();
    market::tls::init();
    let project = env("PROJECT_ID", "local-project");
    let dataset = env("RAW_DATASET", "raw");
    let batch = env("BATCH_SIZE", "500").parse()?;
    let client = market::pubsub::client(&project).await?;
    let bq = Arc::new(Bq::from_env(&project));

    let topic = client.topic(&env("TOPIC", "trades-raw"));
    let dlq = client.topic(&env("DLQ_TOPIC", "trades-dead-letter"));
    for t in [&topic, &dlq] {
        if !t.exists(None).await? {
            t.create(None, None).await?;
        }
    }
    let sub = client.subscription(&env("SUBSCRIPTION", "trades-validator"));
    if !sub.exists(None).await? {
        let cfg = SubscriptionConfig {
            ack_deadline_seconds: 60,
            enable_message_ordering: true,
            dead_letter_policy: Some(DeadLetterPolicy {
                dead_letter_topic: dlq.fully_qualified_name().to_string(),
                max_delivery_attempts: 5,
            }),
            ..Default::default()
        };
        sub.create(topic.fully_qualified_name(), cfg, None).await?;
    }

    let verdicts: IntCounterVec = register_int_counter_vec!(
        "validator_trades_total",
        "Trades by verdict",
        &["verdict", "venue"]
    )?;
    let batches: HistogramVec = register_histogram_vec!(
        "validator_batch_seconds",
        "Pull, validate, insert, ack",
        &["outcome"],
        vec![0.01, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0]
    )?;
    let duplicates = register_int_counter_vec!(
        "validator_duplicates_total",
        "Repeated trade ids dropped before insert",
        &["venue"]
    )?;

    tokio::spawn(async move {
        let app = Router::new()
            .route("/healthz", get(|| async { "ok" }))
            .route(
                "/metrics",
                get(|| async {
                    TextEncoder::new()
                        .encode_to_string(&prometheus::gather())
                        .unwrap_or_default()
                }),
            );
        let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", env("PORT", "8080")))
            .await
            .expect("bind");
        axum::serve(listener, app).await.expect("serve");
    });

    let mut state = State::default();
    let mut seen = Seen {
        set: HashSet::new(),
        order: VecDeque::new(),
        cap: 200_000,
    };
    loop {
        let msgs = match sub.pull(batch, None).await {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!(error = %e, "pull failed");
                tokio::time::sleep(Duration::from_secs(1)).await;
                continue;
            }
        };
        if msgs.is_empty() {
            continue;
        }
        let started = Instant::now();
        let mut accepted = Vec::new();
        let mut rejected = Vec::new();
        for m in &msgs {
            match serde_json::from_slice::<Trade>(&m.message.data) {
                Ok(t) => {
                    if !seen.insert(&t.id) {
                        duplicates.with_label_values(&[&t.venue]).inc();
                        continue;
                    }
                    match state.check(&t) {
                        Verdict::Accept { flags } => {
                            verdicts.with_label_values(&["accepted", &t.venue]).inc();
                            accepted.push((t.id.clone(), trade_row(&t, &flags)));
                        }
                        Verdict::Reject { reason } => {
                            verdicts.with_label_values(&["rejected", &t.venue]).inc();
                            rejected.push((t.id.clone(), json!({"id": t.id, "venue": t.venue, "symbol": t.symbol, "reason": reason, "payload": serde_json::to_string(&t)?, "received_at": t.received_at.to_rfc3339()})));
                        }
                    }
                }
                Err(e) => {
                    verdicts
                        .with_label_values(&["unparseable", "unknown"])
                        .inc();
                    let id = m.message.message_id.clone();
                    rejected.push((id.clone(), json!({"id": id, "venue": null, "symbol": null, "reason": format!("not a trade: {e}"), "payload": String::from_utf8_lossy(&m.message.data), "received_at": Utc::now().to_rfc3339()})));
                }
            }
        }
        let mut ok = true;
        for (table, rows) in [("trades", &accepted), ("quarantine", &rejected)] {
            if rows.is_empty() {
                continue;
            }
            match bq.insert_all(&dataset, table, rows).await {
                Ok(errs) if errs.is_empty() => {}
                Ok(errs) => {
                    tracing::error!(table, count = errs.len(), first = %errs[0].reason, "rows rejected by BigQuery");
                    ok = false;
                }
                Err(e) => {
                    tracing::error!(table, error = %e, "insert failed");
                    ok = false;
                }
            }
        }
        if ok {
            let ids: Vec<String> = msgs.iter().map(|m| m.ack_id.clone()).collect();
            if let Err(e) = sub.ack(ids).await {
                tracing::warn!(error = %e, "ack failed; messages will be redelivered and deduped");
            }
        } else {
            for m in msgs {
                let _ = m.nack().await;
            }
            // Forget this batch's ids so the redelivery is processed, not dropped as a repeat.
            for (id, _) in accepted.iter().chain(rejected.iter()) {
                seen.set.remove(id);
            }
        }
        batches
            .with_label_values(&[if ok { "ok" } else { "nack" }])
            .observe(started.elapsed().as_secs_f64());
    }
}
