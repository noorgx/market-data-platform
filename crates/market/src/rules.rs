//! Validation. A trade is rejected (sent to the quarantine topic) when it cannot be right, and
//! accepted with flags when it is unusual but possible. Thresholds are per symbol in production;
//! one set is enough for the three pairs here.
use std::collections::HashMap;

use chrono::Duration;
use serde::Serialize;

use crate::trade::Trade;

pub const MAX_FUTURE: Duration = Duration::seconds(5);
pub const MAX_AGE: Duration = Duration::days(1);
pub const LATE_AFTER: Duration = Duration::seconds(60);
pub const MAX_JUMP: f64 = 0.10; // vs the venue's last accepted price
pub const MAX_DIVERGENCE: f64 = 0.02; // vs the other venues' last price

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "verdict", rename_all = "lowercase")]
pub enum Verdict {
    Accept { flags: Vec<&'static str> },
    Reject { reason: String },
}

/// Last accepted price per (venue, symbol). Per instance: Pub/Sub ordering keys (venue:symbol)
/// send one key's messages to one subscriber in order, so the state a trade is checked against
/// is that venue's previous trade.
#[derive(Default)]
pub struct State {
    last: HashMap<(String, String), f64>,
}

impl State {
    pub fn check(&mut self, t: &Trade) -> Verdict {
        if !(t.price.is_finite() && t.price > 0.0) {
            return Verdict::Reject {
                reason: format!("price {} is not positive", t.price),
            };
        }
        if !(t.size.is_finite() && t.size > 0.0) {
            return Verdict::Reject {
                reason: format!("size {} is not positive", t.size),
            };
        }
        let skew = t.traded_at - t.received_at;
        if skew > MAX_FUTURE {
            return Verdict::Reject {
                reason: format!("trade time {}s in the future", skew.num_seconds()),
            };
        }
        let age = t.received_at - t.traded_at;
        if age > MAX_AGE {
            return Verdict::Reject {
                reason: format!("trade is {}h old", age.num_hours()),
            };
        }
        let key = (t.venue.clone(), t.symbol.clone());
        if let Some(&last) = self.last.get(&key) {
            let jump = (t.price / last - 1.0).abs();
            if jump > MAX_JUMP {
                return Verdict::Reject {
                    reason: format!("price moved {:.1}% from the last trade", jump * 100.0),
                };
            }
        }
        let mut flags = Vec::new();
        if age > LATE_AFTER {
            flags.push("late");
        }
        let others: Vec<f64> = self
            .last
            .iter()
            .filter(|((v, s), _)| s == &t.symbol && v != &t.venue)
            .map(|(_, p)| *p)
            .collect();
        if let Some(other) = others.first()
            && (t.price / other - 1.0).abs() > MAX_DIVERGENCE
        {
            flags.push("cross_venue_divergence");
        }
        self.last.insert(key, t.price);
        Verdict::Accept { flags }
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;
    use crate::trade::Side;

    fn trade(venue: &str, price: f64, secs_ago: i64) -> Trade {
        let now = Utc::now();
        Trade {
            id: format!("{venue}:BTC-USD:1"),
            venue: venue.into(),
            symbol: "BTC-USD".into(),
            trade_id: "1".into(),
            price,
            size: 0.1,
            side: Side::Buy,
            traded_at: now - Duration::seconds(secs_ago),
            received_at: now,
        }
    }

    #[test]
    fn accepts_a_normal_sequence() {
        let mut s = State::default();
        assert_eq!(
            s.check(&trade("coinbase", 44_000.0, 0)),
            Verdict::Accept { flags: vec![] }
        );
        assert_eq!(
            s.check(&trade("coinbase", 44_010.0, 0)),
            Verdict::Accept { flags: vec![] }
        );
    }

    #[test]
    fn rejects_impossible_values() {
        let mut s = State::default();
        assert!(matches!(
            s.check(&trade("coinbase", 0.0, 0)),
            Verdict::Reject { .. }
        ));
        assert!(matches!(
            s.check(&trade("coinbase", f64::NAN, 0)),
            Verdict::Reject { .. }
        ));
        assert!(matches!(
            s.check(&trade("coinbase", 44_000.0, -30)),
            Verdict::Reject { .. }
        ));
        assert!(matches!(
            s.check(&trade("coinbase", 44_000.0, 2 * 86_400)),
            Verdict::Reject { .. }
        ));
    }

    #[test]
    fn rejects_a_fat_finger_jump_but_keeps_the_last_good_price() {
        let mut s = State::default();
        s.check(&trade("coinbase", 44_000.0, 0));
        assert!(matches!(
            s.check(&trade("coinbase", 4_400.0, 0)),
            Verdict::Reject { .. }
        ));
        assert_eq!(
            s.check(&trade("coinbase", 44_100.0, 0)),
            Verdict::Accept { flags: vec![] }
        );
    }

    #[test]
    fn flags_late_and_divergent_trades_without_rejecting() {
        let mut s = State::default();
        s.check(&trade("kraken", 44_000.0, 0));
        assert_eq!(
            s.check(&trade("coinbase", 45_500.0, 120)),
            Verdict::Accept {
                flags: vec!["late", "cross_venue_divergence"]
            }
        );
    }
}
