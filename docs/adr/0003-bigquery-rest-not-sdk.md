# 0003. BigQuery over REST from Rust

Date: 2026-12-16. Status: accepted.

## Options
| Option | Note |
|---|---|
| google-cloud-bigquery (official) | 0.21, below 1.0 |
| gcp-bigquery-client 0.28 | claims emulator support, but needs a custom `Authenticator` impl (async trait) to skip auth |
| REST with reqwest | two endpoints used (insertAll, queries); token from the Cloud Run metadata server; emulator by base URL |

## Decision
REST, in `crates/market/src/bigquery.rs`, about 120 lines with a token cache refreshed before it expires. Pub/Sub uses `gcloud-pubsub` 1.8, which reads the emulator variable itself.
