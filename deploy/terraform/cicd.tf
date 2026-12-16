# GitHub Actions deploys with short-lived credentials (no keys): Workload Identity Federation.
resource "google_iam_workload_identity_pool" "github" {
  workload_identity_pool_id = "github"
}

resource "google_iam_workload_identity_pool_provider" "github" {
  workload_identity_pool_id          = google_iam_workload_identity_pool.github.workload_identity_pool_id
  workload_identity_pool_provider_id = "github"
  attribute_mapping = {
    "google.subject"       = "assertion.sub"
    "attribute.repository" = "assertion.repository"
    "attribute.ref"        = "assertion.ref"
  }
  # Only this repository's main branch may deploy.
  attribute_condition = "assertion.repository == \"${var.github_repository}\" && assertion.ref == \"refs/heads/main\""
  oidc {
    issuer_uri = "https://token.actions.githubusercontent.com"
  }
}

resource "google_service_account" "deployer" {
  account_id = "md-deployer"
}

resource "google_service_account_iam_member" "github_impersonates_deployer" {
  service_account_id = google_service_account.deployer.name
  role               = "roles/iam.workloadIdentityUser"
  member             = "principalSet://iam.googleapis.com/${google_iam_workload_identity_pool.github.name}/attribute.repository/${var.github_repository}"
}

resource "google_project_iam_member" "deployer" {
  for_each = toset(["roles/run.developer", "roles/artifactregistry.writer", "roles/iam.serviceAccountUser", "roles/cloudbuild.builds.editor"])
  project  = var.project_id
  role     = each.value
  member   = "serviceAccount:${google_service_account.deployer.email}"
}

# Cloud Build builds the four images on every push to main (cloudbuild.yaml).
resource "google_cloudbuild_trigger" "images" {
  name     = "market-data-images"
  location = var.region
  github {
    owner = split("/", var.github_repository)[0]
    name  = split("/", var.github_repository)[1]
    push { branch = "^main$" }
  }
  filename        = "cloudbuild.yaml"
  service_account = google_service_account.deployer.id
}

output "workload_identity_provider" {
  value = google_iam_workload_identity_pool_provider.github.name
}

output "api_url" {
  value = google_cloud_run_v2_service.svc["api"].uri
}
