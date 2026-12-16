resource "google_monitoring_notification_channel" "email" {
  display_name = "market-data on-call"
  type         = "email"
  labels       = { email_address = var.alert_email }
}

# Anything in the dead-letter subscription means a trade failed 5 deliveries.
resource "google_monitoring_alert_policy" "dead_letters" {
  display_name = "market-data: dead letters"
  combiner     = "OR"
  conditions {
    display_name = "dead-letter backlog > 0"
    condition_threshold {
      filter          = "resource.type = \"pubsub_subscription\" AND resource.labels.subscription_id = \"${google_pubsub_subscription.dead_letter_inspect.name}\" AND metric.type = \"pubsub.googleapis.com/subscription/num_undelivered_messages\""
      comparison      = "COMPARISON_GT"
      threshold_value = 0
      duration        = "300s"
      aggregations {
        alignment_period   = "60s"
        per_series_aligner = "ALIGN_MAX"
      }
    }
  }
  notification_channels = [google_monitoring_notification_channel.email.id]
}

# The validator is falling behind when the oldest unacked trade is over 2 minutes old.
resource "google_monitoring_alert_policy" "validator_lag" {
  display_name = "market-data: validator lag"
  combiner     = "OR"
  conditions {
    display_name = "oldest unacked trade > 120 s"
    condition_threshold {
      filter          = "resource.type = \"pubsub_subscription\" AND resource.labels.subscription_id = \"${google_pubsub_subscription.validator.name}\" AND metric.type = \"pubsub.googleapis.com/subscription/oldest_unacked_message_age\""
      comparison      = "COMPARISON_GT"
      threshold_value = 120
      duration        = "300s"
      aggregations {
        alignment_period   = "60s"
        per_series_aligner = "ALIGN_MAX"
      }
    }
  }
  notification_channels = [google_monitoring_notification_channel.email.id]
}
