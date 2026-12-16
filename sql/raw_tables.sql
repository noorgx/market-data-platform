-- Raw landing tables. Locally created by scripts/bootstrap.py in the BigQuery emulator;
-- on GCP by deploy/terraform (same columns, plus day partitioning and clustering).
CREATE TABLE IF NOT EXISTS raw.trades (
  id STRING NOT NULL,
  venue STRING NOT NULL,
  symbol STRING NOT NULL,
  trade_id STRING NOT NULL,
  price FLOAT64 NOT NULL,
  size FLOAT64 NOT NULL,
  side STRING NOT NULL,
  traded_at TIMESTAMP NOT NULL,
  received_at TIMESTAMP NOT NULL,
  ingested_at TIMESTAMP NOT NULL,
  flags ARRAY<STRING>
);
CREATE TABLE IF NOT EXISTS raw.quarantine (
  id STRING NOT NULL,
  venue STRING,
  symbol STRING,
  reason STRING NOT NULL,
  payload STRING,
  received_at TIMESTAMP NOT NULL
);
CREATE TABLE IF NOT EXISTS raw.fx_rates (
  rate_date DATE NOT NULL,
  base STRING NOT NULL,
  currency STRING NOT NULL,
  rate FLOAT64 NOT NULL,
  source STRING NOT NULL
);
