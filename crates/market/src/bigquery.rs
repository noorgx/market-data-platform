//! BigQuery over REST: tabledata.insertAll and jobs.query. The same code talks to BigQuery
//! (token from the Cloud Run metadata server) and to the emulator (BIGQUERY_EMULATOR_HOST, no auth).
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use tokio::sync::Mutex;

pub struct Bq {
    pub project: String,
    base: String,
    http: reqwest::Client,
    emulator: bool,
    token: Mutex<Option<(String, std::time::Instant)>>,
}

#[derive(Debug)]
pub struct InsertError {
    pub index: usize,
    pub reason: String,
}

impl Bq {
    pub fn from_env(project: &str) -> Self {
        let emulator = std::env::var("BIGQUERY_EMULATOR_HOST").ok();
        let base = match &emulator {
            Some(h) => format!("http://{h}/bigquery/v2"),
            None => "https://bigquery.googleapis.com/bigquery/v2".into(),
        };
        Self {
            project: project.into(),
            base,
            http: reqwest::Client::new(),
            emulator: emulator.is_some(),
            token: Mutex::new(None),
        }
    }

    async fn auth(&self, req: reqwest::RequestBuilder) -> Result<reqwest::RequestBuilder> {
        if self.emulator {
            return Ok(req);
        }
        let mut cached = self.token.lock().await;
        if cached
            .as_ref()
            .is_none_or(|(_, at)| at.elapsed().as_secs() > 3000)
        {
            // Cloud Run: the service account's token from the metadata server, refreshed before its hour runs out.
            let v: Value = self
                .http
                .get("http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/default/token")
                .header("Metadata-Flavor", "Google")
                .send()
                .await?
                .json()
                .await?;
            *cached = Some((
                v["access_token"]
                    .as_str()
                    .context("no access_token")?
                    .to_string(),
                std::time::Instant::now(),
            ));
        }
        Ok(req.bearer_auth(&cached.as_ref().unwrap().0))
    }

    /// Streams rows; `insertId` makes a retried batch idempotent (BigQuery dedupes on it).
    pub async fn insert_all(
        &self,
        dataset: &str,
        table: &str,
        rows: &[(String, Value)],
    ) -> Result<Vec<InsertError>> {
        let url = format!(
            "{}/projects/{}/datasets/{dataset}/tables/{table}/insertAll",
            self.base, self.project
        );
        let body = json!({ "rows": rows.iter().map(|(id, row)| json!({"insertId": id, "json": row})).collect::<Vec<_>>() });
        let resp = self
            .auth(self.http.post(url).json(&body))
            .await?
            .send()
            .await?;
        let status = resp.status();
        let v: Value = resp.json().await.unwrap_or(Value::Null);
        if !status.is_success() {
            bail!("insertAll {status}: {v}");
        }
        Ok(v["insertErrors"]
            .as_array()
            .map(|errs| {
                errs.iter()
                    .map(|e| InsertError {
                        index: e["index"].as_u64().unwrap_or(0) as usize,
                        reason: e["errors"].to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    /// Runs standard SQL and returns rows as JSON objects keyed by column name.
    pub async fn query(&self, sql: &str) -> Result<Vec<serde_json::Map<String, Value>>> {
        let url = format!("{}/projects/{}/queries", self.base, self.project);
        let body = json!({"query": sql, "useLegacySql": false, "timeoutMs": 30000});
        let resp = self
            .auth(self.http.post(url).json(&body))
            .await?
            .send()
            .await?;
        let status = resp.status();
        let v: Value = resp.json().await?;
        if !status.is_success() {
            bail!("query {status}: {v}");
        }
        let names: Vec<String> = v["schema"]["fields"]
            .as_array()
            .map(|f| {
                f.iter()
                    .map(|x| x["name"].as_str().unwrap_or("").to_string())
                    .collect()
            })
            .unwrap_or_default();
        Ok(v["rows"]
            .as_array()
            .map(|rows| {
                rows.iter()
                    .map(|r| {
                        names
                            .iter()
                            .cloned()
                            .zip(
                                r["f"]
                                    .as_array()
                                    .cloned()
                                    .unwrap_or_default()
                                    .into_iter()
                                    .map(|c| c["v"].clone()),
                            )
                            .collect()
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    pub async fn ensure_dataset(&self, dataset: &str) -> Result<()> {
        let url = format!("{}/projects/{}/datasets", self.base, self.project);
        let body = json!({"datasetReference": {"projectId": self.project, "datasetId": dataset}});
        let resp = self
            .auth(self.http.post(url).json(&body))
            .await?
            .send()
            .await?;
        if resp.status().is_success() || resp.status().as_u16() == 409 {
            return Ok(());
        }
        bail!(
            "create dataset {dataset}: {}",
            resp.text().await.unwrap_or_default()
        )
    }
}
