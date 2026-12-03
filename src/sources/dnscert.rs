//! DNS cert transparency via Censys (free tier) or direct CT log scraping.
//!
//! For now, we implement a simple CAA + DNS lookup based source.
//! Uses the DNS protocol to find CAA records and known cert transparency logs.

use super::Source;
use async_trait::async_trait;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct DnsCertResponse {
    data: Option<Vec<DnsCertEntry>>,
}

#[derive(Debug, Deserialize)]
struct DnsCertEntry {
    name: Option<String>,
}

pub struct DnsCertSource;

#[async_trait]
impl Source for DnsCertSource {
    fn name(&self) -> &str {
        "dnscert"
    }

    async fn enumerate(
        &self,
        client: &reqwest::Client,
        domain: &str,
        _provider: &str,
    ) -> anyhow::Result<Vec<String>> {
        // Use the free certspotter API (no key required)
        let url = format!("https://api.certspotter.com/v1/issuances?include_subdomains=true&domain={}", domain);

        let resp = client
            .get(&url)
            .header("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) subfinder-rust")
            .send()
            .await?;

        if !resp.status().is_success() {
            return Ok(vec![]);
        }

        let body: Vec<serde_json::Value> = resp.json().await?;

        let mut results = Vec::new();
        for item in &body {
            if let Some(dns_names) = item.get("dns_names").and_then(|v| v.as_array()) {
                for name in dns_names {
                    if let Some(n) = name.as_str() {
                        let n = n.trim();
                        if n.is_empty() {
                            continue;
                        }
                        // Strip wildcard
                        let sub = if let Some(stripped) = n.strip_prefix("*.") {
                            stripped.to_string()
                        } else {
                            n.to_string()
                        };
                        if sub.contains('.') {
                            results.push(sub);
                        }
                    }
                }
            }
        }

        Ok(results)
    }
}
