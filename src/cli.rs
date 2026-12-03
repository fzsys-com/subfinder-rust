use clap::Parser;

#[derive(Debug, Clone, Parser)]
#[command(
    name = "subfinder-rust",
    version,
    about = "Passive subdomain enumeration tool — inspired by subfinder",
)]
pub struct CliArgs {
    /// Target domain (or -d from file)
    #[arg(short, long)]
    pub domain: Option<String>,

    /// Target domain file (one domain per line)
    #[arg(short, long)]
    pub domains: Option<String>,

    /// Sources to use (comma-separated). Default: all free sources
    #[arg(long, value_delimiter = ',')]
    pub sources: Option<Vec<String>>,

    /// Exclude specific sources
    #[arg(long, value_delimiter = ',')]
    pub exclude: Option<Vec<String>>,

    /// Output file
    #[arg(short, long)]
    pub output: Option<String>,

    /// Maximum results (0 = unlimited)
    #[arg(long, default_value_t = 0)]
    pub max_results: usize,

    /// Rate limit per source (requests/sec)
    #[arg(long, default_value_t = 10)]
    pub rate_limit: u32,

    /// Timeout in seconds
    #[arg(long, default_value_t = 30)]
    pub timeout: u64,

    /// Filter with regex (only match)
    #[arg(long)]
    pub filter_regex: Option<String>,

    /// Filter with regex (exclude match)
    #[arg(long)]
    pub exclude_regex: Option<String>,

    /// JSON output
    #[arg(long)]
    pub json: bool,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Provider config file (JSON with API keys)
    #[arg(long)]
    pub provider_config: Option<String>,
}

impl CliArgs {
    pub fn resolve_domains(&self) -> anyhow::Result<Vec<String>> {
        let mut domains = Vec::new();
        if let Some(d) = &self.domain {
            domains.push(d.trim().to_string());
        }
        if let Some(file) = &self.domains {
            let content = std::fs::read_to_string(file)
                .map_err(|e| anyhow::anyhow!("Failed to read domain file {}: {}", file, e))?;
            for line in content.lines() {
                let line = line.trim();
                if !line.is_empty() && !line.starts_with('#') {
                    domains.push(line.to_string());
                }
            }
        }
        if domains.is_empty() {
            anyhow::bail!("No domains specified. Use -d <domain> or -d <file>.");
        }
        Ok(domains)
    }

    pub fn load_providers(&self) -> std::collections::HashMap<String, String> {
        let mut providers = std::collections::HashMap::new();
        if let Some(path) = &self.provider_config {
            if let Ok(content) = std::fs::read_to_string(path) {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                    for (key, val) in json.as_object().into_iter().flatten() {
                        if let Some(s) = val.as_str() {
                            providers.insert(key.clone(), s.to_string());
                        }
                    }
                }
            }
        }
        // Also check env vars for common providers
        for (env, key) in [
            ("CENSYS_API_ID", "censys"),
            ("CENSYS_API_SECRET", "censys_secret"),
            ("SECURITYTRAILS_API_KEY", "securitytrails"),
            ("SHODAN_API_KEY", "shodan"),
            ("VIRUSTOTAL_API_KEY", "virustotal"),
            ("ALIYUN_ACCESS_KEY_ID", "aliyun"),
            ("ALIYUN_ACCESS_KEY_SECRET", "aliyun_secret"),
        ] {
            if let Ok(val) = std::env::var(env) {
                if !val.is_empty() {
                    providers.entry(key.to_string()).or_insert(val);
                }
            }
        }
        providers
    }
}
