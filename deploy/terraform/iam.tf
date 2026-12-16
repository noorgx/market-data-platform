# One service account per service, each with only what it does.
resource "google_service_account" "svc" {
  for_each     = toset(["ingest", "validator", "api", "fx", "dataform", "scheduler"])
  account_id   = "md-${each.value}"
  display_name = "market-data ${each.value}"
}

resource "google_pubsub_topic_iam_member" "ingest_publish" {
  topic  = google_pubsub_topic.trades.id
  role   = "roles/pubsub.publisher"
  member = "serviceAccount:${google_service_account.svc["ingest"].email}"
}

resource "google_pubsub_subscription_iam_member" "validator_pull" {
  subscription = google_pubsub_subscription.validator.id
  role         = "roles/pubsub.subscriber"
  member       = "serviceAccount:${google_service_account.svc["validator"].email}"
}

resource "google_bigquery_dataset_iam_member" "raw_writers" {
  for_each   = toset(["validator", "fx"])
  dataset_id = google_bigquery_dataset.raw.dataset_id
  role       = "roles/bigquery.dataEditor"
  member     = "serviceAccount:${google_service_account.svc[each.value].email}"
}

resource "google_bigquery_dataset_iam_member" "api_reads_analytics" {
  dataset_id = google_bigquery_dataset.analytics.dataset_id
  role       = "roles/bigquery.dataViewer"
  member     = "serviceAccount:${google_service_account.svc["api"].email}"
}

resource "google_project_iam_member" "job_users" {
  for_each = toset(["api", "dataform"])
  project  = var.project_id
  role     = "roles/bigquery.jobUser"
  member   = "serviceAccount:${google_service_account.svc[each.value].email}"
}

resource "google_bigquery_dataset_iam_member" "dataform_rw" {
  for_each   = { analytics = google_bigquery_dataset.analytics.dataset_id, assertions = google_bigquery_dataset.assertions.dataset_id }
  dataset_id = each.value
  role       = "roles/bigquery.dataEditor"
  member     = "serviceAccount:${google_service_account.svc["dataform"].email}"
}

resource "google_bigquery_dataset_iam_member" "dataform_reads_raw" {
  dataset_id = google_bigquery_dataset.raw.dataset_id
  role       = "roles/bigquery.dataViewer"
  member     = "serviceAccount:${google_service_account.svc["dataform"].email}"
}
