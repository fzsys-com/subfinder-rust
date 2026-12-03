//! Runner: orchestrate passive subdomain enumeration across sources.

use crate::cli::CliArgs;
use crate::filter::{SubdomainFilter, SubdomainSet};
use crate::output::OutputWriter;
use crate::rate::RateLimiter;
use crate::sources::{self, Source};
use std::collections::HashMap;
use std::sync::Arc;

pub struct Runner {
    args: CliArgs,
    providers: HashMap<String, String>,
    sources: Vec<Box<dyn Source>>,
    rate_limiter: Arc<RateLimiter>,
}

impl Runner {
    pub fn new(args: &CliArgs) -> anyhow::Result<Self> {
        let providers = args.load_providers();

        let excluded: Vec<String> = args
            .exclude
            .clone()
            .unwrap_or_default()
            .iter()
            .map(|s| s.to_lowercase())
            .collect();

        let available = sources::available_sources();

        let selected: Vec<String> = if let Some(ref srcs) = args.sources {
            srcs.iter().map(|s| s.to_lowercase()).collect()
        } else {
            available.iter().map(|s| s.to_string()).collect()
        };

        let mut runner_sources: Vec<Box<dyn Source>> = Vec::new();
        for name in &selected {
            if excluded.contains(name) {
                continue;
            }
            if let Some(src) = sources::create_source(name, &providers) {
                runner_sources.push(src);
            }
        }

        if runner_sources.is_empty() {
            anyhow::bail!(
                "No valid sources configured. Available: {:?}",
                available
            );
        }

        Ok(Self {
            args: args.clone(),
            providers,
            sources: runner_sources,
            rate_limiter: Arc::new(RateLimiter::new(args.rate_limit)),
        })
    }

    pub async fn run(&self) -> anyhow::Result<usize> {
        let domains = self.args.resolve_domains()?;
        let max_results = self.args.max_results;

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(self.args.timeout))
            .danger_accept_invalid_certs(true)
            .build()?;

        let mut writer = OutputWriter::new(&self.args.output, self.args.json)?;
        let mut seen = SubdomainSet::new();
        let total_found = Arc::new(tokio::sync::Mutex::new(0usize));

        for domain in &domains {
            let filter = SubdomainFilter::new(
                domain,
                self.args.filter_regex.as_deref(),
                self.args.exclude_regex.as_deref(),
            )?;

            // Run all sources sequentially (simple and correct)
            for source in &self.sources {
                self.rate_limiter.acquire().await;
                let provider = self
                    .providers
                    .get(source.name())
                    .cloned()
                    .unwrap_or_default();
                let source_name = source.name().to_string();

                let result = source
                    .enumerate(&client, domain, &provider)
                    .await;

                match result {
                    Ok(subdomains) => {
                        let mut new_count = 0usize;
                        for sub in &subdomains {
                            if !filter.validate(sub) {
                                continue;
                            }
                            if seen.insert(sub) {
                                if max_results > 0 {
                                    let mut total = total_found.lock().await;
                                    if *total >= max_results {
                                        break;
                                    }
                                    *total += 1;
                                }
                                if let Err(e) = writer.write(sub, &source_name) {
                                    eprintln!("Write error: {}", e);
                                }
                                new_count += 1;
                            }
                        }
                        if self.args.verbose {
                            eprintln!("[{}] {} → {} new subdomains", source_name, domain, new_count);
                        }
                    }
                    Err(e) => {
                        if self.args.verbose {
                            eprintln!("[{}] {}: {}", source_name, domain, e);
                        }
                    }
                }
            }
        }

        let total = *total_found.lock().await;
        if self.args.verbose {
            eprintln!("Total: {} unique subdomains", total);
        }

        Ok(total)
    }
}
