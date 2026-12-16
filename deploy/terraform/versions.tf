terraform {
  required_version = ">= 1.9"
  required_providers {
    google = { source = "hashicorp/google", version = "~> 8.12" }
  }
}

provider "google" {
  project        = var.project_id
  region         = var.region
  default_labels = { app = "market-data", env = var.env }
}
