//! Shared model and rules for the market data services.
//! - `trade`: the normalized trade every venue's feed is turned into
//! - `venues`: parsers for Coinbase and Kraken messages
//! - `rules`: validation (schema, sanity, clock skew, price jumps)
//! - `bigquery`: a small REST client (insertAll, query) that works against BigQuery and the emulator
//! - `pubsub`: client setup that honors PUBSUB_EMULATOR_HOST
pub mod bigquery;
pub mod pubsub;
pub mod rules;
pub mod tls;
pub mod trade;
pub mod venues;
