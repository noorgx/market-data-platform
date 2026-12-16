use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// One trade, the same shape whatever venue it came from. `id` is `venue:symbol:trade_id`, the
/// dedupe key all the way down (Pub/Sub attribute, BigQuery insertId, MERGE key in Dataform).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trade {
    pub id: String,
    pub venue: String,
    pub symbol: String,
    pub trade_id: String,
    pub price: f64,
    pub size: f64,
    pub side: Side,
    pub traded_at: DateTime<Utc>,
    pub received_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Buy,
    Sell,
}

impl Trade {
    pub fn key(venue: &str, symbol: &str, trade_id: &str) -> String {
        format!("{venue}:{symbol}:{trade_id}")
    }
}

/// Symbols in one spelling across venues: "BTC-USD".
pub fn normalize_symbol(raw: &str) -> String {
    raw.replace('/', "-").to_uppercase()
}
