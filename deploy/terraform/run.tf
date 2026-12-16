locals {
  services = {
    # min 1: the WebSockets and the pull loop must keep running; CPU always allocated.
    feed-ingest = { sa = "ingest", min = 1, max = 1, always_cpu = true, public = false }
    validator   = { sa = "validator", min = 1, max = 5, always_cpu = true, public = false }
    api         = { sa = "api", min = 0, max = 10, always_cpu = false, public = true }
  }
}

resource "google_cloud_run_v2_service" "svc" {
  for_each            = local.services
  name                = each.key
  location            = var.region
  deletion_protection = false
  ingress             = each.value.public ? "INGRESS_TRAFFIC_ALL" : "INGRESS_TRAFFIC_INTERNAL_ONLY"
  template {
    service_account = google_service_account.svc[each.value.sa].email
    scaling {
      min_instance_count = each.value.min
      max_instance_count = each.value.max
    }
    containers {
      image = "${local.image}/${each.key}:${var.image_tag}"
      resources {
        limits            = { cpu = "1", memory = "512Mi" }
        cpu_idle          = !each.value.always_cpu
        startup_cpu_boost = true
      }
      env {
        name  = "PROJECT_ID"
        value = var.project_id
      }
      startup_probe {
        http_get { path = "/healthz" }
      }
      liveness_probe {
        http_get { path = "/healthz" }
      }
    }
  }
  depends_on = [google_project_service.apis]
}

resource "google_cloud_run_v2_service_iam_member" "api_public" {
  name     = google_cloud_run_v2_service.svc["api"].name
  location = var.region
  role     = "roles/run.invoker"
  member   = "allUsers"
}

resource "google_cloud_run_v2_job" "fx_loader" {
  name                = "fx-loader"
  location            = var.region
  deletion_protection = false
  template {
    template {
      service_account = google_service_account.svc["fx"].email
      max_retries     = 3
      containers {
        image = "${local.image}/fx-loader:${var.image_tag}"
        env {
          name  = "PROJECT_ID"
          value = var.project_id
        }
      }
    }
  }
}

resource "google_cloud_run_v2_job_iam_member" "scheduler_runs_fx" {
  name     = google_cloud_run_v2_job.fx_loader.name
  location = var.region
  role     = "roles/run.invoker"
  member   = "serviceAccount:${google_service_account.svc["scheduler"].email}"
}

# ECB publishes around 16:00 CET on working days.
resource "google_cloud_scheduler_job" "fx_daily" {
  name      = "fx-loader-daily"
  schedule  = "30 16 * * 1-5"
  time_zone = "Europe/Berlin"
  http_target {
    http_method = "POST"
    uri         = "https://${var.region}-run.googleapis.com/apis/run.googleapis.com/v1/namespaces/${var.project_id}/jobs/${google_cloud_run_v2_job.fx_loader.name}:run"
    oauth_token {
      service_account_email = google_service_account.svc["scheduler"].email
    }
  }
}
