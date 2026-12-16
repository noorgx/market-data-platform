# 0001. GCP-native code, emulators locally, Terraform for the real thing

Date: 2026-12-16. Status: accepted.

## Context
The target is Cloud Run, Pub/Sub, BigQuery and Dataform. No GCP account exists yet, so every service must run and be tested locally without one.

## Decision
- **Pub/Sub:** the official emulator (`google-cloud-cli:573.0.0-emulators`). Clients honor `PUBSUB_EMULATOR_HOST`.
- **BigQuery:** goccy/bigquery-emulator 0.8.1. Services call the REST API; `BIGQUERY_EMULATOR_HOST` switches the base URL and drops auth.
- **Dataform:** it cannot run against the emulator. `scripts/transform.py` runs the SQL that `dataform compile --json` produces, in dependency order: incremental MERGE on the uniqueKey, then assertions. On GCP, Dataform runs the same project.
- **Real GCP:** `deploy/terraform` (google provider 8.x) holds all of it.

## Emulator gaps found and handled
| Gap | Handling |
|---|---|
| No `CREATE OR REPLACE TABLE` | local runner drops then creates |
| `MERGE` source must be a table | local runner stages the incremental slice first |
| `dataset.INFORMATION_SCHEMA` not addressable | REST `tables.get` for existence and columns |
| No partition pruning or BigQuery subscriptions | partitioning lives in Terraform only; a Cloud Run consumer writes to BigQuery so local and cloud paths match |
