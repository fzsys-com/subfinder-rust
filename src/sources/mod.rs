//! Passive subdomain enumeration sources.

mod crtsh;
mod securitytrails;
mod dnscert;
mod hackertarget;
mod dnsdumpster;
mod urlscan;

pub use crtsh::CrtshSource;
pub use securitytrails::SecurityTrailsSource;
pub use dnscert::DnsCertSource;
pub use hackertarget::HackerTargetSource;
pub use dnsdumpster::DnsDumpsterSource;
pub use urlscan::UrlscanSource;

use async_trait::async_trait;

/// A passive subdomain enumeration source.
#[async_trait]
pub trait Source: Send + Sync {
    fn name(&self) -> &str;

    fn requires_key(&self) -> bool {
        false
    }

    async fn enumerate(
        &self,
        client: &reqwest::Client,
        domain: &str,
        provider: &str,
    ) -> anyhow::Result<Vec<String>>;
}

pub fn available_sources() -> Vec<&'static str> {
    vec!["crtsh", "certspotter", "hackertarget", "dnsdumpster", "urlscan", "securitytrails"]
}

pub fn create_source(
    name: &str,
    providers: &std::collections::HashMap<String, String>,
) -> Option<Box<dyn Source>> {
    match name {
        "crtsh" => Some(Box::new(CrtshSource)),
        "certspotter" => Some(Box::new(DnsCertSource)),
        "hackertarget" => Some(Box::new(HackerTargetSource)),
        "dnsdumpster" => Some(Box::new(DnsDumpsterSource)),
        "urlscan" => Some(Box::new(UrlscanSource)),
        "securitytrails" => {
            let key = providers.get("securitytrails");
            Some(Box::new(SecurityTrailsSource {
                api_key: key.cloned().unwrap_or_default(),
            }))
        }
        _ => None,
    }
}
