//! HackerTarget source.
//!
//! Free, no API key required.
//! API: https://api.hackertarget.com/hostsearch/?q=domain.com

use super::Source;
use async_trait::async_trait;

pub struct HackerTargetSource;

#[async_trait]
impl Source for HackerTargetSource {
    fn name(&self) -> &str {
        "hackertarget"
    }

    async fn enumerate(
        &self,
        client: &reqwest::Client,
        domain: &str,
        _provider: &str,
    ) -> anyhow::Result<Vec<String>> {
        let url = format!("https://api.hackertarget.com/hostsearch/?q={}", domain);

        let resp = client
            .get(&url)
            .header("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) subfinder-rust")
            .send()
            .await?;

        if !resp.status().is_success() {
            return Ok(vec![]);
        }

        let body = resp.text().await?;
        let mut results = Vec::new();

        for line in body.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            // Format: subdomain,ip
            if let Some(comma_pos) = line.find(',') {
                let sub = line[..comma_pos].trim();
                if !sub.is_empty() && sub.contains('.') {
                    results.push(sub.to_string());
                }
            }
        }

        Ok(results)
    }
}
