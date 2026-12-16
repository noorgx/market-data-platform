resource "google_bigquery_dataset" "raw" {
  dataset_id = "raw"
  location   = "US"
  depends_on = [google_project_service.apis]
}

resource "google_bigquery_dataset" "analytics" {
  dataset_id = "analytics"
  location   = "US"
}

resource "google_bigquery_dataset" "assertions" {
  dataset_id                  = "assertions"
  location                    = "US"
  default_table_expiration_ms = 7 * 24 * 3600 * 1000
}

# Same columns as sql/raw_tables.sql (the local emulator schema), plus partitioning and clustering.
resource "google_bigquery_table" "trades" {
  dataset_id          = google_bigquery_dataset.raw.dataset_id
  table_id            = "trades"
  deletion_protection = true
  time_partitioning {
    type          = "DAY"
    field         = "traded_at"
    expiration_ms = 400 * 24 * 3600 * 1000
  }
  clustering = ["symbol", "venue"]
  schema = jsonencode([
    { name = "id", type = "STRING", mode = "REQUIRED" },
    { name = "venue", type = "STRING", mode = "REQUIRED" },
    { name = "symbol", type = "STRING", mode = "REQUIRED" },
    { name = "trade_id", type = "STRING", mode = "REQUIRED" },
    { name = "price", type = "FLOAT64", mode = "REQUIRED" },
    { name = "size", type = "FLOAT64", mode = "REQUIRED" },
    { name = "side", type = "STRING", mode = "REQUIRED" },
    { name = "traded_at", type = "TIMESTAMP", mode = "REQUIRED" },
    { name = "received_at", type = "TIMESTAMP", mode = "REQUIRED" },
    { name = "ingested_at", type = "TIMESTAMP", mode = "REQUIRED" },
    { name = "flags", type = "STRING", mode = "REPEATED" },
  ])
}

resource "google_bigquery_table" "quarantine" {
  dataset_id          = google_bigquery_dataset.raw.dataset_id
  table_id            = "quarantine"
  deletion_protection = true
  time_partitioning {
    type  = "DAY"
    field = "received_at"
  }
  schema = jsonencode([
    { name = "id", type = "STRING", mode = "REQUIRED" },
    { name = "venue", type = "STRING", mode = "NULLABLE" },
    { name = "symbol", type = "STRING", mode = "NULLABLE" },
    { name = "reason", type = "STRING", mode = "REQUIRED" },
    { name = "payload", type = "STRING", mode = "NULLABLE" },
    { name = "received_at", type = "TIMESTAMP", mode = "REQUIRED" },
  ])
}

resource "google_bigquery_table" "fx_rates" {
  dataset_id          = google_bigquery_dataset.raw.dataset_id
  table_id            = "fx_rates"
  deletion_protection = true
  schema = jsonencode([
    { name = "rate_date", type = "DATE", mode = "REQUIRED" },
    { name = "base", type = "STRING", mode = "REQUIRED" },
    { name = "currency", type = "STRING", mode = "REQUIRED" },
    { name = "rate", type = "FLOAT64", mode = "REQUIRED" },
    { name = "source", type = "STRING", mode = "REQUIRED" },
  ])
}
