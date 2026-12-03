//! crt.sh (Certificate Transparency) source.
//!
//! Free, no API key required.
//! API: https://crt.sh/?q=%25.domain.com&output=json

use super::Source;
use async_trait::async_trait;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct CrtshResponse {
    name: Option<String>,
    common_name: Option<String>,
}

pub struct CrtshSource;

#[async_trait]
impl Source for CrtshSource {
    fn name(&self) -> &str {
        "crtsh"
    }

    async fn enumerate(
        &self,
        client: &reqwest::Client,
        domain: &str,
        _provider: &str,
    ) -> anyhow::Result<Vec<String>> {
        let url = format!(
            "https://crt.sh/?q=%25.{}&output=json",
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

        let body: Vec<CrtshResponse> = resp.json().await?;

        let mut results = Vec::new();
        for item in &body {
            // Try common_name first (may contain wildcards like *.domain.com)
            if let Some(cn) = &item.common_name {
                let cn = cn.trim();
                if !cn.is_empty() && !cn.starts_with('[') {
                    // Strip wildcard prefix
                    let sub = if let Some(stripped) = cn.strip_prefix("*.") {
                        stripped.to_string()
                    } else {
                        cn.to_string()
                    };
                    if sub.contains('.') {
                        results.push(sub);
                    }
                }
            }

            // Also try name field (may be SAN)
            if let Some(name) = &item.name {
                let name = name.trim();
                if !name.is_empty() {
                    let sub = if let Some(stripped) = name.strip_prefix("*.") {
                        stripped.to_string()
                    } else {
                        name.to_string()
                    };
                    if sub.contains('.') {
                        results.push(sub);
                    }
                }
            }
        }

        Ok(results)
    }
}
