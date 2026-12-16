//! Venue message parsers. Non-trade messages (subscriptions, heartbeats, snapshots) return no trades.
use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::trade::{Side, Trade, normalize_symbol};

fn side(s: &str) -> Option<Side> {
    match s {
        "buy" => Some(Side::Buy),
        "sell" => Some(Side::Sell),
        _ => None,
    }
}

fn num(v: &Value) -> Option<f64> {
    match v {
        Value::String(s) => s.parse().ok(),
        Value::Number(n) => n.as_f64(),
        _ => None,
    }
}

fn ts(v: &Value) -> Option<DateTime<Utc>> {
    v.as_str()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.with_timezone(&Utc))
}

/// Coinbase Exchange "match" (and "last_match", the one sent right after subscribing).
pub fn coinbase(msg: &Value, received_at: DateTime<Utc>) -> Vec<Result<Trade, String>> {
    let kind = msg["type"].as_str().unwrap_or("");
    if kind != "match" && kind != "last_match" {
        return vec![];
    }
    vec![(|| {
        let symbol = normalize_symbol(msg["product_id"].as_str().ok_or("missing product_id")?);
        let trade_id = msg["trade_id"]
            .as_u64()
            .ok_or("missing trade_id")?
            .to_string();
        Ok(Trade {
            id: Trade::key("coinbase", &symbol, &trade_id),
            venue: "coinbase".into(),
            price: num(&msg["price"]).ok_or("bad price")?,
            size: num(&msg["size"]).ok_or("bad size")?,
            side: side(msg["side"].as_str().unwrap_or("")).ok_or("bad side")?,
            traded_at: ts(&msg["time"]).ok_or("bad time")?,
            symbol,
            trade_id,
            received_at,
        })
    })()]
}

/// Kraken WebSocket v2 "trade" channel: one message carries several trades.
pub fn kraken(msg: &Value, received_at: DateTime<Utc>) -> Vec<Result<Trade, String>> {
    if msg["channel"] != "trade" || !matches!(msg["type"].as_str(), Some("update" | "snapshot")) {
        return vec![];
    }
    msg["data"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .map(|t| {
                    let symbol = normalize_symbol(t["symbol"].as_str().ok_or("missing symbol")?);
                    let trade_id = t["trade_id"]
                        .as_u64()
                        .ok_or("missing trade_id")?
                        .to_string();
                    Ok(Trade {
                        id: Trade::key("kraken", &symbol, &trade_id),
                        venue: "kraken".into(),
                        price: num(&t["price"]).ok_or("bad price")?,
                        size: num(&t["qty"]).ok_or("bad qty")?,
                        side: side(t["side"].as_str().unwrap_or("")).ok_or("bad side")?,
                        traded_at: ts(&t["timestamp"]).ok_or("bad timestamp")?,
                        symbol,
                        trade_id,
                        received_at,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(path: &str) -> Vec<(String, Value, DateTime<Utc>)> {
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|l| {
                let v: Value = serde_json::from_str(l).unwrap();
                let at =
                    DateTime::from_timestamp_millis(v["received_ms"].as_i64().unwrap()).unwrap();
                (
                    v["venue"].as_str().unwrap().to_string(),
                    v["raw"].clone(),
                    at,
                )
            })
            .collect()
    }

    #[test]
    fn parses_every_recorded_trade_from_both_venues() {
        let mut ok = 0;
        for (venue, raw, at) in fixture("../../fixtures/coinbase.jsonl")
            .into_iter()
            .chain(fixture("../../fixtures/kraken.jsonl"))
        {
            let parsed = if venue == "coinbase" {
                coinbase(&raw, at)
            } else {
                kraken(&raw, at)
            };
            for t in parsed {
                let t = t.expect("recorded trades all parse");
                assert!(t.price > 0.0 && t.size > 0.0);
                assert!(["BTC-USD", "ETH-USD", "SOL-USD"].contains(&t.symbol.as_str()));
                ok += 1;
            }
        }
        assert!(ok > 1000, "only {ok} trades parsed");
    }

    #[test]
    fn ignores_control_messages() {
        let now = Utc::now();
        assert!(coinbase(&serde_json::json!({"type": "subscriptions"}), now).is_empty());
        assert!(kraken(&serde_json::json!({"channel": "heartbeat"}), now).is_empty());
    }

    #[test]
    fn reports_malformed_trades_instead_of_dropping_them() {
        let bad = serde_json::json!({"type": "match", "product_id": "BTC-USD", "trade_id": 1, "price": "abc", "size": "1", "side": "buy", "time": "2026-12-16T00:00:00Z"});
        assert_eq!(
            coinbase(&bad, Utc::now()),
            vec![Err("bad price".to_string())]
        );
    }
}
