//! DNSDumpster source.
//!
//! Free, no API key required (unofficial).
//! Uses the DNSDumpster web interface.

use super::Source;
use async_trait::async_trait;

pub struct DnsDumpsterSource;

#[async_trait]
impl Source for DnsDumpsterSource {
    fn name(&self) -> &str {
        "dnsdumpster"
    }

    async fn enumerate(
        &self,
        client: &reqwest::Client,
        domain: &str,
        _provider: &str,
    ) -> anyhow::Result<Vec<String>> {
        let url = format!("https://dnsdumpster.com/api/v1/dns/?domain={}", domain);

        let resp = client
            .get(&url)
            .header("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) subfinder-rust")
            .send()
            .await?;

        if !resp.status().is_success() {
            return Ok(vec![]);
        }

        let body: serde_json::Value = resp.json().await?;
        let mut results = Vec::new();

        if let Some(array) = body.as_array() {
            for item in array {
                if let Some(name) = item.get("name").and_then(|v| v.as_str()) {
                    let name = name.trim().trim_end_matches('.');
                    if !name.is_empty() && name.contains('.') {
                        results.push(name.to_string());
                    }
                }
            }
        }

        Ok(results)
    }
}
