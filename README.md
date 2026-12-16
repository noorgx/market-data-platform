# Market Data Platform: live crypto trades on GCP, validated in Rust, modeled in BigQuery

Showcase project (not client work). Public trade feeds from Coinbase and Kraken flow through Rust services on Cloud Run and Pub/Sub into BigQuery, with these steps:

1. Every trade is validated: impossible values go to quarantine, unusual ones are flagged.
2. Duplicates are removed at three points.
3. Dataform builds one-minute candles, a cross-venue spread, EUR prices (ECB reference rates) and an hourly data-quality table, with assertions.
4. A live dashboard reads the marts.

Everything runs locally on the official Pub/Sub emulator and the BigQuery emulator; Terraform describes the real GCP setup.

Rust (axum 0.8, tokio, tokio-tungstenite, gcloud-pubsub) · Cloud Run · Pub/Sub (ordering keys, dead-letter topic) · BigQuery · Dataform 3.2 · Cloud Scheduler · Cloud Build · Terraform (google 8.x) · React 19 + shadcn/ui

![Dashboard](docs/screenshots/01-dashboard.png)

## Results

E2E_RESULTS_PLACEHOLDER

## How it works

| Step | What happens |
|---|---|
| feed-ingest | Holds both WebSockets (reconnect with backoff, a silent socket counts as dead after 30 s). Parses into one `Trade` shape, `id = venue:symbol:trade_id`. Publishes with ordering key `venue:symbol`. |
| validator | Pulls up to 500 trades. **Rejects:** non-positive or non-finite price or size; a timestamp over 5 s in the future; a trade over 1 day old; a price jump over 10% from the venue's last trade. **Flags:** trades over 60 s late; a price more than 2% from the other venue. Inserts with `insertId = id` and acks only after BigQuery accepts the batch. |
| Dead letters | A failed insert nacks the batch. After 5 deliveries the message goes to `trades-dead-letter`, and any dead letter raises an alert. |
| Dataform | `stg_trades` (first ingest per id), `candles_1m` (incremental MERGE of the last 10 minutes), `cross_venue_spread`, `prices_eur`, `data_quality`, plus 6 assertions (unique keys, non-null, `low <= open/close <= high`, positive prices). |
| fx-loader | Cloud Run job, weekdays 16:30 CET: ECB euro reference rates, idempotent by date and currency. |
| api | Read-only JSON from the marts with a 5 s cache, so viewers do not each run a query. |

**Local and cloud use the same code.**

- `PUBSUB_EMULATOR_HOST` and `BIGQUERY_EMULATOR_HOST` switch the services to the emulators.
- Dataform cannot run against the emulator, so `scripts/transform.py` runs the compiled project instead: same SQL, same dependency order, incremental MERGE, assertions.

**Emulator gaps found and handled** (details in [ADR 0001](docs/adr/0001-local-first-gcp.md)):

- no `CREATE OR REPLACE`
- `IF NOT EXISTS` ignored
- MERGE takes only a table as source
- no `dataset.INFORMATION_SCHEMA`

## Screenshots

SCREENSHOTS_PLACEHOLDER

## Architecture

![Containers](docs/diagrams/2-containers.png)

All 9 diagrams are pages of [docs/diagrams/architecture.drawio](docs/diagrams/architecture.drawio). They come from `scripts/generate_diagrams.py`.

1. [context](docs/diagrams/1-context.png)
2. [containers](docs/diagrams/2-containers.png)
3. [GCP deployment](docs/diagrams/3-deployment-gcp.png)
4. [data flow](docs/diagrams/4-data-flow.png)
5. [sequence with failure paths](docs/diagrams/5-sequence.png)
6. [use cases](docs/diagrams/6-use-cases.png)
7. [modules](docs/diagrams/7-modules.png)
8. [data model](docs/diagrams/8-data-model.png)
9. [state machines](docs/diagrams/9-state-machines.png)

Decisions in [docs/adr](docs/adr):

- emulators locally, Terraform for GCP
- the validator pulls in batches and stays idempotent
- BigQuery over REST from Rust
- the choice of feeds

## Run it

Needs Docker; Python 3.12+ and Node 24 for the local Dataform runner.

```bash
docker compose up -d --build        # emulators, bootstrap, feed-ingest (live feeds), validator, transform loop, api :8081, dashboard :5191
docker compose run --rm fx-loader   # load today's ECB rates
sh scripts/e2e_local.sh 20000 2000  # replay recorded trades with 10% duplicates end to end, then check every count
cargo test --workspace              # parsers on every recorded message, validation rules, ECB parser
```

Dashboard: http://localhost:5191. Without live feeds, `python scripts/load_fixtures.py --shift-to-now && python scripts/transform.py` fills the marts from the recordings.

## Deploy

`deploy/terraform` (`terraform validate` passes):

- **Cloud Run:**
  - feed-ingest: 1 instance, CPU always on
  - validator: 1 to 5 instances
  - api: 0 to 10 instances, public
  - fx-loader: a job run by Cloud Scheduler
  - each with its own service account and only the roles it needs
- **Pub/Sub:** ordering, a dead-letter topic after 5 attempts, and an inspect subscription
- **BigQuery:** raw tables partitioned by day and clustered by symbol and venue
- **Dataform:** a repository with a release every 30 minutes and a run every 5 minutes
- **Cloud Monitoring alerts:** any dead letter, and validator lag over 120 s
- **Delivery:** Artifact Registry, a Cloud Build trigger (`cloudbuild.yaml`), and Workload Identity Federation for GitHub limited to the main branch

CI (`.github/workflows/ci.yml`):

- `cargo fmt`, clippy and tests
- the full replay on the emulators with count checks
- dashboard build
- Terraform validate

## Todo (needs the owner)

- GitHub Actions billing: CI is committed but has not run.
- A GCP project with billing, and a yes for the spend, to run `terraform apply`.
- Looker Studio, if wanted: it cannot be provisioned from code. The included dashboard reads the same marts.

## Limits

LIMITS_PLACEHOLDER
