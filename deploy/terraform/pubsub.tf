resource "google_pubsub_topic" "trades" {
  name                       = "trades-raw"
  message_retention_duration = "86400s"
  depends_on                 = [google_project_service.apis]
}

resource "google_pubsub_topic" "dead_letter" {
  name = "trades-dead-letter"
}

resource "google_pubsub_subscription" "validator" {
  name                       = "trades-validator"
  topic                      = google_pubsub_topic.trades.id
  ack_deadline_seconds       = 60
  enable_message_ordering    = true
  message_retention_duration = "604800s"
  retry_policy {
    minimum_backoff = "5s"
    maximum_backoff = "300s"
  }
  dead_letter_policy {
    dead_letter_topic     = google_pubsub_topic.dead_letter.id
    max_delivery_attempts = 5
  }
}

# Keeps dead letters readable for inspection and replay.
resource "google_pubsub_subscription" "dead_letter_inspect" {
  name                       = "trades-dead-letter-inspect"
  topic                      = google_pubsub_topic.dead_letter.id
  message_retention_duration = "604800s"
}

# The Pub/Sub service agent forwards to the dead-letter topic and acks on the source subscription.
locals {
  pubsub_agent = "serviceAccount:service-${data.google_project.this.number}@gcp-sa-pubsub.iam.gserviceaccount.com"
}

resource "google_pubsub_topic_iam_member" "dlq_publisher" {
  topic  = google_pubsub_topic.dead_letter.id
  role   = "roles/pubsub.publisher"
  member = local.pubsub_agent
}

resource "google_pubsub_subscription_iam_member" "dlq_subscriber" {
  subscription = google_pubsub_subscription.validator.id
  role         = "roles/pubsub.subscriber"
  member       = local.pubsub_agent
}
