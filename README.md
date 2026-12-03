# subfinder-rust

Passive subdomain enumeration tool written in Rust — inspired by [subfinder](https://github.com/projectdiscovery/subfinder).

## Features

- **Passive Enumeration**: No direct DNS queries to the target — uses external sources
- **6 Built-in Sources**: crt.sh, CertSpotter, HackerTarget, DNSDumpster, URLScan, SecurityTrails
- **Concurrent**: Tokio async runtime for parallel source queries
- **Rate Limiting**: Configurable per-source rate limit
- **Regex Filters**: Include/exclude subdomains with regex
- **Deduplication**: Automatic subdomain deduplication
- **JSON Output**: Optional JSON output with source attribution
- **Provider Config**: Load API keys from JSON file or environment variables

## Installation

```bash
cargo install subfinder-rust
# or
git clone https://github.com/fzsys-com/subfinder-rust
cd subfinder-rust && cargo build --release
```

## Usage

```bash
# Basic enumeration
subfinder-rust -d example.com

# Multiple domains
subfinder-rust -d example.com test.com

# Domains from file
subfinder-rust -d domains.txt

# Specific sources only
subfinder-rust -d example.com -source crtsh,securitytrails

# Exclude sources
subfinder-rust -d example.com -exclude dnsdumpster

# JSON output to file
subfinder-rust -d example.com --json -o results.json

# Filter with regex
subfinder-rust -d example.com --filter-regex '^api\.'
subfinder-rust -d example.com --exclude-regex 'static|cdn'

# Rate limit and timeout
subfinder-rust -d example.com --rate-limit 5 --timeout 30

# With API keys (provider config)
subfinder-rust -d example.com --provider-config keys.json

# Verbose
subfinder-rust -d example.com -v
```

## Sources

| Source | Key Required | Description |
|--------|-------------|-------------|
| `crtsh` | No | Certificate Transparency logs (crt.sh) |
| `certspotter` | No | CT log monitoring (certspotter.com) |
| `hackertarget` | No | HackerTarget host search |
| `dnsdumpster` | No | DNS records from DNSDumpster |
| `urlscan` | No | URLScan.io search results |
| `securitytrails` | Yes | SecurityTrails API (free tier: 500 req/day) |

### API Keys

Set via environment variables:
```bash
export SECURITYTRAILS_API_KEY="your-key"
export CENSUS_API_ID="your-id"
export CENSUS_API_SECRET="your-secret"
export SHODAN_API_KEY="your-key"
```

Or via provider config file:
```json
{
    "securitytrails": "your-api-key",
    "censys": "your-api-id",
    "censys_secret": "your-api-secret"
}
```

## Architecture

```
subfinder-rust/
├── src/
│   ├── main.rs              # CLI entry point
│   ├── lib.rs               # Library exports
│   ├── cli.rs               # CLI arguments (clap)
│   ├── runner.rs            # Orchestration: sources × domains
│   ├── sources/
│   │   ├── mod.rs           # Source trait + registry
│   │   ├── crtsh.rs         # crt.sh (CT logs)
│   │   ├── dnscert.rs       # CertSpotter (CT logs)
│   │   ├── hackertarget.rs  # HackerTarget
│   │   ├── dnsdumpster.rs   # DNSDumpster
│   │   ├── urlscan.rs       # URLScan.io
│   │   └── securitytrails.rs # SecurityTrails API
│   ├── filter.rs            # Subdomain validation + dedup
│   ├── output.rs            # Output formatting (JSON/text)
│   └── rate.rs              # Rate limiter
├── .github/workflows/       # CI
├── Cargo.toml
└── README.md
```

### Flow

1. **Parse**: CLI args → domains, sources, filters, rate limit
2. **Load Providers**: API keys from env/config
3. **For each domain**:
   - Query each source concurrently (rate-limited)
   - Validate subdomains (format + base domain + regex)
   - Deduplicate
4. **Output**: Stream to stdout/file

## Testing

```bash
cargo test
```

7 unit tests covering: CLI parsing, subdomain filter, dedup, output formatting.

## Comparison with subfinder (Go)

| Feature | subfinder (Go) | subfinder-rust |
|---------|---------------|----------------|
| Language | Go | Rust |
| Async | goroutines | Tokio |
| Sources | 50+ | 6 (extensible) |
| Rate Limit | Per-source | Per-source |
| Output | JSON/text | JSON/text |
| Binary Size | ~30MB | ~5MB |

## License

MIT
