# Market Data Platform: live crypto trades on GCP, validated in Rust, modeled in BigQuery

Showcase project (not client work). Public trade feeds from Coinbase and Kraken flow through Rust services on Cloud Run and Pub/Sub into BigQuery.

- **Validation:** impossible values go to quarantine, unusual ones are flagged.
- **Dedupe:** duplicates are removed at three points.
- **Dataform:** one-minute candles, a cross-venue spread, EUR prices (ECB reference rates) and an hourly data-quality table, with assertions.
- **Dashboard:** a live view reads the marts.
- **Local run:** the official Pub/Sub emulator and the BigQuery emulator; Terraform describes the real GCP setup.

![Dashboard](docs/screenshots/01-dashboard.png)

## Results

All measured locally on the emulators (Docker Desktop, one machine).

| What | Number |
|---|---|
| End to end, 20,000 recorded trades + 10% duplicate deliveries | 21,892 messages published in **12 s**, 0 publish failures; all 20,000 trades in BigQuery **12 to 13 s** after the first publish (2 runs) |
| Dedupe | the validator dropped all 1,892 repeats before insert; raw = staging = trades in candles = **20,000 exactly**; 6 of 6 assertions pass |
| Validator batches | 314 to 342 batches (pull, validate, insertAll, ack), **28 to 30 ms** mean (2 runs) |
| 100,000 trades at a 10,000/s target | about 1,970 messages/s published (108,254 in 55 s; the Pub/Sub emulator with 3 ordering keys is the limit); 100,000 of 100,000 in BigQuery after 111 s |
| Live feeds | about 21 trades/s across both venues (BTC, ETH, SOL); a transform cycle (6 models + 6 assertions) takes about 2 s |
| Tests | 8 Rust tests: parser on every recorded message (1,173 trades), validation rules, ECB parser; plus the replay with count checks |

## What testing found

1. Every service crashed on its first TLS connection: two rustls crypto backends came in through dependencies, and rustls refuses to choose. Each service now installs one explicitly.
2. The incremental candles model never inserted anything when it started from an empty table (`MAX(minute)` is NULL). Real Dataform behaves the same; the model now falls back to the epoch.
3. The data quality table counted new trades as duplicates, because it compared raw rows with a staging table built moments earlier. Duplicates are now counted from one read of the raw table.
4. This machine's clock runs about 3 s behind exchange time (negative ingest delays). Cloud Run hosts are NTP-synced, and the 5 s future-skew rule tolerates the gap.

## How it works

Stack: Rust (axum 0.8, tokio, tokio-tungstenite, gcloud-pubsub) · Cloud Run · Pub/Sub (ordering keys, dead-letter topic) · BigQuery · Dataform 3.2 · Cloud Scheduler · Cloud Build · Terraform (google 8.x) · React 19 + shadcn/ui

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

Live feeds, local emulators, about 13 minutes after start (the transform runs every 60 s). The negative delays in the quality table are this machine's clock running about 3 s behind the exchanges (see What testing found).

<!-- gallery:screenshots:start -->
5 screenshots from local runs (showcase, not client data).

<table>
<tr><td width="50%" valign="top"><a href="docs/screenshots/01-dashboard.png"><img src="docs/screenshots/01-dashboard.png" alt="BTC-USD: closes by venue, cross-venue gap in basis points, data quality per hour"></a><br><sub>BTC-USD: closes by venue, cross-venue gap in basis points, data quality per hour</sub></td><td width="50%" valign="top"><a href="docs/screenshots/02-eth-hover.png"><img src="docs/screenshots/02-eth-hover.png" alt="ETH-USD with the crosshair tooltip"></a><br><sub>ETH-USD with the crosshair tooltip</sub></td></tr>
<tr><td width="50%" valign="top"><a href="docs/screenshots/03-sol.png"><img src="docs/screenshots/03-sol.png" alt="SOL-USD"></a><br><sub>SOL-USD</sub></td><td width="50%" valign="top"><a href="docs/screenshots/04-e2e-replay.png"><img src="docs/screenshots/04-e2e-replay.png" alt="Replay of 20,000 trades with 1,892 duplicates: all in BigQuery 12 s after the first publish, 6 of 6 assertions pass"></a><br><sub>Replay of 20,000 trades with 1,892 duplicates: all in BigQuery 12 s after the first publish, 6 of 6 assertions pass</sub></td></tr>
<tr><td width="50%" valign="top"><a href="docs/screenshots/05-api.png"><img src="docs/screenshots/05-api.png" alt="Rust API: latest close per symbol and hourly data quality (feed delay p50 12 ms, p95 19 ms)"></a><br><sub>Rust API: latest close per symbol and hourly data quality (feed delay p50 12 ms, p95 19 ms)</sub></td></tr>
</table>
<!-- gallery:screenshots:end -->

## Architecture

<!-- gallery:architecture:start -->
Nine draw.io diagrams; source in `docs/diagrams/architecture.drawio`. Click for full size.

<table>
<tr><td width="33%" valign="top"><a href="docs/diagrams/1-context.png"><img src="docs/diagrams/1-context.png" alt="1. System context"></a><br><sub>1. System context</sub></td><td width="33%" valign="top"><a href="docs/diagrams/2-containers.png"><img src="docs/diagrams/2-containers.png" alt="2. Containers"></a><br><sub>2. Containers</sub></td><td width="33%" valign="top"><a href="docs/diagrams/3-deployment.png"><img src="docs/diagrams/3-deployment.png" alt="3. Deployment (GCP)"></a><br><sub>3. Deployment (GCP)</sub></td></tr>
<tr><td width="33%" valign="top"><a href="docs/diagrams/4-data-flow.png"><img src="docs/diagrams/4-data-flow.png" alt="4. Data flow"></a><br><sub>4. Data flow</sub></td><td width="33%" valign="top"><a href="docs/diagrams/5-sequence.png"><img src="docs/diagrams/5-sequence.png" alt="5. Sequence: validation with failure paths"></a><br><sub>5. Sequence: validation with failure paths</sub></td><td width="33%" valign="top"><a href="docs/diagrams/6-use-cases.png"><img src="docs/diagrams/6-use-cases.png" alt="6. Use cases"></a><br><sub>6. Use cases</sub></td></tr>
<tr><td width="33%" valign="top"><a href="docs/diagrams/7-modules.png"><img src="docs/diagrams/7-modules.png" alt="7. Modules"></a><br><sub>7. Modules</sub></td><td width="33%" valign="top"><a href="docs/diagrams/8-data-model.png"><img src="docs/diagrams/8-data-model.png" alt="8. Data model"></a><br><sub>8. Data model</sub></td><td width="33%" valign="top"><a href="docs/diagrams/9-state-machines.png"><img src="docs/diagrams/9-state-machines.png" alt="9. State machines"></a><br><sub>9. State machines</sub></td></tr>
</table>
<!-- gallery:architecture:end -->

Diagram source is generated by `scripts/generate_diagrams.py`.

## Run it

Needs Docker; Python 3.12+ and Node 24 for the local Dataform runner.

```bash
docker compose up -d --build        # emulators, bootstrap, feed-ingest (live feeds), validator, transform loop, api :8081, dashboard :5191
docker compose run --rm fx-loader   # load today's ECB rates
sh scripts/e2e_local.sh 20000 2000  # replay recorded trades with 10% duplicates end to end, then check every count
cargo test --workspace              # parsers on every recorded message, validation rules, ECB parser
```

Dashboard: http://localhost:5191. Without live feeds, `python scripts/load_fixtures.py --shift-to-now && python scripts/transform.py` fills the marts from the recordings.

## Cloud version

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

## Decisions

<!-- gallery:decisions:start -->
- [0001. GCP-native code, emulators locally, Terraform for the real thing](docs/adr/0001-local-first-gcp.md)
- [0002. Validator pulls in batches; idempotent from the feed to the marts](docs/adr/0002-validator-pull-batches.md)
- [0003. BigQuery over REST from Rust](docs/adr/0003-bigquery-rest-not-sdk.md)
- [0004. Feeds: Coinbase and Kraken trades, ECB reference rates](docs/adr/0004-feeds.md)
<!-- gallery:decisions:end -->

## Limits

- The BigQuery emulator's SQL engine runs out of memory building staging over 100,000 rows (a window function). Load tests above 20,000 trades check ingest only; real BigQuery has no such limit.
- Validation state (last price per market) lives in the validator's memory; a restart re-learns it from the next trade per market.
- Looker Studio is not in code; the included dashboard covers the same views.

### Todo (needs the owner)

- GitHub Actions billing: CI is committed but has not run.
- A GCP project with billing, and a yes for the spend, to run `terraform apply`.
- Looker Studio, if wanted: it cannot be provisioned from code. The included dashboard reads the same marts.
