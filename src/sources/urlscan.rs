//! URLScan source.
//!
//! Free, no API key required for basic usage.
//! API: https://urlscan.io/api/v1/search/?q=domain%3Adomain.com

use super::Source;
use async_trait::async_trait;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct UrlscanResponse {
    results: Option<Vec<UrlscanResult>>,
}

#[derive(Debug, Deserialize)]
struct UrlscanResult {
    page: Option<UrlscanPage>,
}

#[derive(Debug, Deserialize)]
struct UrlscanPage {
    domain: Option<String>,
    hostname: Option<String>,
    url: Option<String>,
}

pub struct UrlscanSource;

#[async_trait]
impl Source for UrlscanSource {
    fn name(&self) -> &str {
        "urlscan"
    }

    async fn enumerate(
        &self,
        client: &reqwest::Client,
        domain: &str,
        _provider: &str,
    ) -> anyhow::Result<Vec<String>> {
        let url = format!(
            "https://urlscan.io/api/v1/search/?q=domain%3A{}&size=100",
            domain
        );

        let resp = client
            .get(&url)
            .header("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) subfinder-rust")
            .send()
            .await?;

        if !resp.status().is_success() {
            return Ok(vec![]);
        }

        let body: UrlscanResponse = resp.json().await?;
        let mut results = Vec::new();

        if let Some(results_list) = body.results {
            for item in &results_list {
                if let Some(page) = &item.page {
                    if let Some(hostname) = &page.hostname {
                        if !hostname.is_empty() && hostname.contains('.') {
                            results.push(hostname.clone());
                        }
                    }
                    if let Some(domain_name) = &page.domain {
                        if !domain_name.is_empty() && domain_name.contains('.') {
                            results.push(domain_name.clone());
                        }
                    }
                }
            }
        }

        Ok(results)
    }
}
