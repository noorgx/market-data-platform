//! api (Cloud Run): read-only JSON for the dashboard, from the Dataform marts. Each query result is
//! cached for CACHE_SECONDS, so dashboard viewers do not each run a BigQuery job.
use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use market::bigquery::Bq;
use prometheus::{IntCounterVec, TextEncoder, register_int_counter_vec};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::Mutex;

struct App {
    bq: Bq,
    analytics: String,
    cache: Mutex<HashMap<String, (Instant, Value)>>,
    ttl: Duration,
    hits: IntCounterVec,
}

type Shared = Arc<App>;

const SYMBOLS: [&str; 3] = ["BTC-USD", "ETH-USD", "SOL-USD"];

async fn cached(app: &App, key: String, sql: String) -> Result<Value, (StatusCode, String)> {
    if let Some((at, v)) = app.cache.lock().await.get(&key)
        && at.elapsed() < app.ttl
    {
        app.hits.with_label_values(&["hit"]).inc();
        return Ok(v.clone());
    }
    app.hits.with_label_values(&["miss"]).inc();
    let rows = app
        .bq
        .query(&sql)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    let v = json!(rows);
    app.cache
        .lock()
        .await
        .insert(key, (Instant::now(), v.clone()));
    Ok(v)
}

#[derive(Deserialize)]
struct CandleQ {
    symbol: String,
    #[serde(default = "sixty")]
    minutes: u32,
}
fn sixty() -> u32 {
    60
}

async fn latest(State(app): State<Shared>) -> Result<Json<Value>, (StatusCode, String)> {
    let a = &app.analytics;
    let sql = format!(
        "SELECT venue, symbol, close, minute FROM (SELECT *, ROW_NUMBER() OVER (PARTITION BY venue, symbol ORDER BY minute DESC) rn FROM `{a}.candles_1m`) WHERE rn = 1 ORDER BY symbol, venue"
    );
    cached(&app, "latest".into(), sql).await.map(Json)
}

async fn candles(
    State(app): State<Shared>,
    Query(q): Query<CandleQ>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if !SYMBOLS.contains(&q.symbol.as_str()) {
        return Err((StatusCode::BAD_REQUEST, "unknown symbol".into()));
    }
    let minutes = q.minutes.clamp(5, 24 * 60);
    let a = &app.analytics;
    // Symbol is checked against a fixed list above, so it is safe to inline.
    let sql = format!(
        "SELECT venue, minute, open, high, low, close, volume, trades FROM `{a}.candles_1m` WHERE symbol = '{s}' AND minute >= TIMESTAMP_SUB((SELECT MAX(minute) FROM `{a}.candles_1m`), INTERVAL {minutes} MINUTE) ORDER BY minute",
        s = q.symbol
    );
    cached(&app, format!("candles:{}:{minutes}", q.symbol), sql)
        .await
        .map(Json)
}

async fn spread(State(app): State<Shared>) -> Result<Json<Value>, (StatusCode, String)> {
    let a = &app.analytics;
    let sql = format!(
        "SELECT symbol, minute, spread_bps FROM `{a}.cross_venue_spread` WHERE minute >= TIMESTAMP_SUB((SELECT MAX(minute) FROM `{a}.cross_venue_spread`), INTERVAL 60 MINUTE) ORDER BY minute"
    );
    cached(&app, "spread".into(), sql).await.map(Json)
}

async fn quality(State(app): State<Shared>) -> Result<Json<Value>, (StatusCode, String)> {
    let a = &app.analytics;
    let sql = format!("SELECT * FROM `{a}.data_quality` ORDER BY hour DESC, venue LIMIT 48");
    cached(&app, "quality".into(), sql).await.map(Json)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().json().init();
    market::tls::init();
    let project = std::env::var("PROJECT_ID").unwrap_or_else(|_| "local-project".into());
    let app = Arc::new(App {
        analytics: format!(
            "{project}.{}",
            std::env::var("ANALYTICS_DATASET").unwrap_or_else(|_| "analytics".into())
        ),
        bq: Bq::from_env(&project),
        cache: Mutex::new(HashMap::new()),
        ttl: Duration::from_secs(
            std::env::var("CACHE_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(5),
        ),
        hits: register_int_counter_vec!("api_cache_total", "Cache hits and misses", &["result"])?,
    });
    let router = Router::new()
        .route("/api/latest", get(latest))
        .route("/api/candles", get(candles))
        .route("/api/spread", get(spread))
        .route("/api/quality", get(quality))
        .route("/healthz", get(|| async { "ok" }))
        .route(
            "/metrics",
            get(|| async {
                TextEncoder::new()
                    .encode_to_string(&prometheus::gather())
                    .unwrap_or_default()
            }),
        )
        .with_state(app);
    let listener = tokio::net::TcpListener::bind(format!(
        "0.0.0.0:{}",
        std::env::var("PORT").unwrap_or_else(|_| "8080".into())
    ))
    .await?;
    axum::serve(listener, router).await?;
    Ok(())
}
