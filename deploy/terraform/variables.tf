variable "project_id" {
  type = string
}
variable "region" {
  type    = string
  default = "us-central1"
}
variable "env" {
  type    = string
  default = "prod"
}
variable "image_tag" {
  description = "Tag of the four service images in Artifact Registry"
  type        = string
}
variable "github_repository" {
  description = "owner/repo allowed to deploy through Workload Identity Federation"
  type        = string
}
variable "dataform_git_url" {
  description = "Git URL of this repository (Dataform reads dataform/ from it)"
  type        = string
}
variable "dataform_git_token_secret" {
  description = "Secret Manager secret version holding a read token for the repository"
  type        = string
}
variable "alert_email" {
  type = string
}
