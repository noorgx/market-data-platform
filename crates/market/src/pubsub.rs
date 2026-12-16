//! Pub/Sub client: the emulator when PUBSUB_EMULATOR_HOST is set, else Google Cloud with ADC.
use anyhow::Result;
use gcloud_pubsub::client::{Client, ClientConfig};

pub async fn client(project: &str) -> Result<Client> {
    let mut config = ClientConfig::default();
    if std::env::var("PUBSUB_EMULATOR_HOST").is_err() {
        config = config.with_auth().await?;
    }
    config.project_id = Some(project.to_string());
    Ok(Client::new(config).await?)
}
