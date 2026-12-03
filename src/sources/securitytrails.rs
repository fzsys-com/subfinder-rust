//! SecurityTrails source.
//!
//! Requires API key: https://securitytrails.com/api
//! API: https://api.securitytrails.com/v1/domain/{domain}/subdomains

use super::Source;
use async_trait::async_trait;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct StResponse {
    subdomains: Option<Vec<String>>,
    #[serde(flatten)]
    details: serde_json::Value,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum StSubResult {
    List(Vec<String>),
    Object(StResponse),
}

pub struct SecurityTrailsSource {
    pub api_key: String,
}

#[async_trait]
impl Source for SecurityTrailsSource {
    fn name(&self) -> &str {
        "securitytrails"
    }

    fn requires_key(&self) -> bool {
        !self.api_key.is_empty() || true
    }

    async fn enumerate(
        &self,
        client: &reqwest::Client,
        domain: &str,
        _provider: &str,
    ) -> anyhow::Result<Vec<String>> {
        if self.api_key.is_empty() {
            return Ok(vec![]);
        }

        let url = format!("https://api.securitytrails.com/v1/domain/{}/subdomains", domain);

        let resp = client
            .get(&url)
            .header("APIKEY", &self.api_key)
            .header("User-Agent", "subfinder-rust")
            .send()
            .await?;

        if !resp.status().is_success() {
            return Ok(vec![]);
        }

        let json: serde_json::Value = resp.json().await?;

        let mut results = Vec::new();

        // The response can be either a plain list or an object with "subdomains"
        if let Some(arr) = json.as_array() {
            for item in arr {
                if let Some(s) = item.as_str() {
                    results.push(s.to_string());
                }
            }
        } else if let Some(obj) = json.as_object() {
            if let Some(subs) = obj.get("subdomains") {
                if let Some(arr) = subs.as_array() {
                    for item in arr {
                        if let Some(s) = item.as_str() {
                            results.push(s.to_string());
                        }
                    }
                }
            }
        }

        Ok(results)
    }
}
