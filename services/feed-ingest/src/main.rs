//! feed-ingest (Cloud Run, min 1 instance): holds the venue WebSockets, turns each message into
//! normalized trades and publishes them to Pub/Sub. Ordering key venue:symbol keeps each market in
//! order for the validator; the trade id goes in an attribute for dedupe downstream.
//! REPLAY_FILE replays recorded messages at REPLAY_RATE per second instead (load tests).
use std::{sync::Arc, time::Duration};

use anyhow::Result;
use axum::{Router, routing::get};
use chrono::Utc;
use futures::{SinkExt, StreamExt};
use gcloud_googleapis::pubsub::v1::PubsubMessage;
use gcloud_pubsub::publisher::{Awaiter, Publisher};
use market::{trade::Trade, venues};
use prometheus::{IntCounterVec, TextEncoder, register_int_counter_vec};
use serde_json::{Value, json};
use tokio_tungstenite::{connect_async, tungstenite::Message};

struct Metrics {
    trades: IntCounterVec,
    parse_errors: IntCounterVec,
    reconnects: IntCounterVec,
}

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

async fn publish(
    p: &Publisher,
    m: &Metrics,
    venue: &str,
    trades: Vec<Result<Trade, String>>,
) -> Vec<Awaiter> {
    let mut out = Vec::new();
    for t in trades {
        match t {
            Ok(t) => {
                let msg = PubsubMessage {
                    data: serde_json::to_vec(&t).expect("trade serializes"),
                    ordering_key: format!("{}:{}", t.venue, t.symbol),
                    attributes: [
                        ("id".to_string(), t.id.clone()),
                        ("venue".into(), t.venue.clone()),
                        ("symbol".into(), t.symbol.clone()),
                    ]
                    .into(),
                    ..Default::default()
                };
                // The publisher batches and retries; live mode drops the awaiter, replay waits on it.
                out.push(p.publish(msg).await);
                m.trades.with_label_values(&[venue]).inc();
            }
            Err(e) => {
                tracing::warn!(venue, error = %e, "unparseable trade");
                m.parse_errors.with_label_values(&[venue]).inc();
            }
        }
    }
    out
}

async fn run_venue(venue: &'static str, p: Arc<Publisher>, m: Arc<Metrics>) {
    let (url, sub) = match venue {
        "coinbase" => (
            "wss://ws-feed.exchange.coinbase.com",
            json!({"type": "subscribe", "product_ids": ["BTC-USD", "ETH-USD", "SOL-USD"], "channels": ["matches"]}),
        ),
        _ => (
            "wss://ws.kraken.com/v2",
            json!({"method": "subscribe", "params": {"channel": "trade", "symbol": ["BTC/USD", "ETH/USD", "SOL/USD"]}}),
        ),
    };
    let mut backoff = Duration::from_secs(1);
    loop {
        match connect_async(url).await {
            Ok((mut ws, _)) => {
                tracing::info!(venue, "connected");
                if ws.send(Message::text(sub.to_string())).await.is_ok() {
                    backoff = Duration::from_secs(1);
                    // A silent socket is a dead socket: both venues send something every few seconds.
                    while let Ok(Some(Ok(msg))) =
                        tokio::time::timeout(Duration::from_secs(30), ws.next()).await
                    {
                        if let Message::Text(text) = msg
                            && let Ok(v) = serde_json::from_str::<Value>(&text)
                        {
                            let now = Utc::now();
                            let trades = if venue == "coinbase" {
                                venues::coinbase(&v, now)
                            } else {
                                venues::kraken(&v, now)
                            };
                            drop(publish(&p, &m, venue, trades).await);
                        }
                    }
                }
            }
            Err(e) => tracing::warn!(venue, error = %e, "connect failed"),
        }
        m.reconnects.with_label_values(&[venue]).inc();
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(Duration::from_secs(60));
    }
}

/// Replays recorded messages at a fixed rate, giving every pass new trade ids, plus DUP_RATE of
/// trades published twice, to test throughput and dedupe end to end.
async fn replay(
    path: String,
    rate: u64,
    total: u64,
    dup_rate: f64,
    p: Arc<Publisher>,
    m: Arc<Metrics>,
) -> u64 {
    let lines: Vec<Value> = std::fs::read_to_string(&path)
        .expect("replay file")
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let mut trades: Vec<Trade> = Vec::new();
    for l in &lines {
        let at = Utc::now();
        let parsed = if l["venue"] == "coinbase" {
            venues::coinbase(&l["raw"], at)
        } else {
            venues::kraken(&l["raw"], at)
        };
        trades.extend(parsed.into_iter().flatten());
    }
    let mut tick = tokio::time::interval(Duration::from_millis(10));
    let per_tick = (rate / 100).max(1);
    let mut sent = 0u64;
    let mut pass = 0u64;
    let mut pending = Vec::new();
    while sent < total {
        tick.tick().await;
        for _ in 0..per_tick {
            let base = &trades[(sent as usize) % trades.len()];
            if (sent as usize).is_multiple_of(trades.len()) {
                pass += 1;
            }
            let mut t = base.clone();
            t.trade_id = format!("{}-r{pass}", base.trade_id);
            t.id = Trade::key(&t.venue, &t.symbol, &t.trade_id);
            let now = Utc::now();
            t.traded_at = now;
            t.received_at = now;
            let dup = (sent as f64 * dup_rate).fract() + dup_rate >= 1.0;
            let venue = t.venue.clone();
            pending.extend(publish(&p, &m, &venue, vec![Ok(t.clone())]).await);
            if dup {
                pending.extend(publish(&p, &m, &venue, vec![Ok(t)]).await);
            }
            sent += 1;
        }
    }
    let published = pending.len();
    let mut failed = 0u64;
    for a in pending {
        if a.get().await.is_err() {
            failed += 1;
        }
    }
    tracing::info!(sent, published, failed, "replay finished");
    failed
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().json().init();
    market::tls::init();
    let project = env("PROJECT_ID", "local-project");
    let client = market::pubsub::client(&project).await?;
    let topic = client.topic(&env("TOPIC", "trades-raw"));
    if !topic.exists(None).await? {
        topic.create(None, None).await?;
    }
    let publisher = Arc::new(topic.new_publisher(None));
    let metrics = Arc::new(Metrics {
        trades: register_int_counter_vec!("ingest_trades_total", "Trades published", &["venue"])?,
        parse_errors: register_int_counter_vec!(
            "ingest_parse_errors_total",
            "Messages that failed to parse",
            &["venue"]
        )?,
        reconnects: register_int_counter_vec!(
            "ingest_reconnects_total",
            "WebSocket reconnects",
            &["venue"]
        )?,
    });

    if let Ok(path) = std::env::var("REPLAY_FILE") {
        let rate = env("REPLAY_RATE", "1000").parse()?;
        let total = env("REPLAY_TOTAL", "60000").parse()?;
        let dup = env("DUP_RATE", "0.1").parse()?;
        if std::env::var("REPLAY_EXIT").is_ok() {
            // CI and load tests: publish everything, wait for every ack from Pub/Sub, exit.
            let failed = replay(path, rate, total, dup, publisher.clone(), metrics.clone()).await;
            std::process::exit(if failed == 0 { 0 } else { 1 });
        }
        tokio::spawn(replay(
            path,
            rate,
            total,
            dup,
            publisher.clone(),
            metrics.clone(),
        ));
    } else {
        for v in env("VENUES", "coinbase,kraken").split(',') {
            let v: &'static str = if v == "coinbase" {
                "coinbase"
            } else {
                "kraken"
            };
            tokio::spawn(run_venue(v, publisher.clone(), metrics.clone()));
        }
    }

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
    let listener =
        tokio::net::TcpListener::bind(format!("0.0.0.0:{}", env("PORT", "8080"))).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
