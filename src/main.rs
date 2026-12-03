use clap::Parser;
use subfinder_rust::cli::CliArgs;
use subfinder_rust::runner::Runner;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = CliArgs::parse();

    if args.domain.is_none() && args.domains.is_none() {
        println!("subfinder-rust: passive subdomain enumeration tool");
        println!("Usage: subfinder-rust -d <domain> [options]");
        println!("Run with --help for full options.");
        return Ok(());
    }

    let runner = Runner::new(&args)?;
    let count = runner.run().await?;

    if args.verbose {
        eprintln!("Done: {} subdomains", count);
    }

    Ok(())
}
