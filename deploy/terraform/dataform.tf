resource "google_dataform_repository" "models" {
  provider        = google
  name            = "market-data"
  region          = var.region
  service_account = google_service_account.svc["dataform"].email
  git_remote_settings {
    url                                 = var.dataform_git_url
    default_branch                      = "main"
    authentication_token_secret_version = var.dataform_git_token_secret
  }
  workspace_compilation_overrides {
    default_database = var.project_id
  }
  depends_on = [google_project_service.apis]
}

resource "google_dataform_repository_release_config" "main" {
  provider      = google
  repository    = google_dataform_repository.models.name
  region        = var.region
  name          = "main"
  git_commitish = "main"
  cron_schedule = "*/30 * * * *"
  code_compilation_config {
    default_database = var.project_id
  }
}

# Runs the models every 5 minutes; candles_1m is incremental, so a run touches only recent minutes.
resource "google_dataform_repository_workflow_config" "every_5_min" {
  provider       = google
  repository     = google_dataform_repository.models.name
  region         = var.region
  name           = "every-5-min"
  release_config = google_dataform_repository_release_config.main.id
  cron_schedule  = "*/5 * * * *"
  invocation_config {
    transitive_dependencies_included = true
    service_account                  = google_service_account.svc["dataform"].email
  }
}
