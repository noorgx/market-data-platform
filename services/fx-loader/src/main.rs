//! fx-loader (Cloud Run job, daily via Cloud Scheduler): ECB euro reference rates into raw.fx_rates.
//! insertId = date:currency, so a rerun on the same day adds nothing; staging keeps one row per key.
use anyhow::{Context, Result};
use market::bigquery::Bq;
use regex::Regex;
use serde_json::json;

const ECB: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml";

/// (date, [(currency, rate)]) from the ECB daily XML.
pub fn parse(xml: &str) -> Result<(String, Vec<(String, f64)>)> {
    let date = Regex::new(r#"time=['"](\d{4}-\d{2}-\d{2})['"]"#)?
        .captures(xml)
        .context("no date in ECB file")?[1]
        .to_string();
    let rates = Regex::new(r#"currency=['"]([A-Z]{3})['"]\s+rate=['"]([0-9.]+)['"]"#)?
        .captures_iter(xml)
        .filter_map(|c| c[2].parse().ok().map(|r| (c[1].to_string(), r)))
        .collect::<Vec<_>>();
    anyhow::ensure!(rates.len() >= 20, "only {} rates parsed", rates.len());
    Ok((date, rates))
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().json().init();
    market::tls::init();
    let project = std::env::var("PROJECT_ID").unwrap_or_else(|_| "local-project".into());
    let xml = match std::env::var("FX_FILE") {
        Ok(path) => std::fs::read_to_string(path)?,
        Err(_) => reqwest::get(ECB).await?.error_for_status()?.text().await?,
    };
    let (date, rates) = parse(&xml)?;
    let rows: Vec<_> = rates
        .iter()
        .map(|(c, r)| (format!("{date}:{c}"), json!({"rate_date": date, "base": "EUR", "currency": c, "rate": r, "source": "ECB"})))
        .collect();
    let errs = Bq::from_env(&project)
        .insert_all(
            &std::env::var("RAW_DATASET").unwrap_or_else(|_| "raw".into()),
            "fx_rates",
            &rows,
        )
        .await?;
    anyhow::ensure!(
        errs.is_empty(),
        "{} rows rejected: {}",
        errs.len(),
        errs[0].reason
    );
    tracing::info!(date, currencies = rows.len(), "fx rates loaded");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_the_ecb_daily_file() {
        let (date, rates) =
            super::parse(&std::fs::read_to_string("../../fixtures/eurofxref-daily.xml").unwrap())
                .unwrap();
        assert_eq!(date.len(), 10);
        assert!(
            rates
                .iter()
                .any(|(c, r)| c == "USD" && *r > 0.5 && *r < 2.0)
        );
    }
}
