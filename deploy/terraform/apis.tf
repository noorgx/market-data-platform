locals {
  apis = ["run", "pubsub", "bigquery", "dataform", "cloudbuild", "artifactregistry", "cloudscheduler", "secretmanager", "iamcredentials", "monitoring"]
}

resource "google_project_service" "apis" {
  for_each           = toset(local.apis)
  service            = "${each.value}.googleapis.com"
  disable_on_destroy = false
}

data "google_project" "this" {}

resource "google_artifact_registry_repository" "images" {
  repository_id = "market-data"
  location      = var.region
  format        = "DOCKER"
  cleanup_policies {
    id     = "keep-last-20"
    action = "KEEP"
    most_recent_versions { keep_count = 20 }
  }
  depends_on = [google_project_service.apis]
}

locals {
  image = "${var.region}-docker.pkg.dev/${var.project_id}/${google_artifact_registry_repository.images.repository_id}"
}
