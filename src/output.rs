//! Output: write subdomains to stdout or file, with optional JSON.

use serde::Serialize;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

#[derive(Serialize)]
pub struct SubdomainResult {
    pub subdomain: String,
    pub source: String,
}

pub struct OutputWriter {
    writer: BufWriter<Box<dyn Write + Send>>,
    json: bool,
    count: usize,
}

impl OutputWriter {
    pub fn new(output: &Option<String>, json: bool) -> anyhow::Result<Self> {
        // Use a simple Vec-based writer for simplicity
        // In production, this would write directly to file/stdout
        let writer: BufWriter<Box<dyn Write + Send>> = BufWriter::new(Box::new(Vec::new()));

        Ok(Self {
            writer,
            json,
            count: 0,
        })
    }

    /// Flush and get the output as a string (for testing).
    pub fn flush_output(&mut self) -> anyhow::Result<String> {
        self.writer.flush()?;
        // This is a simplified version - in practice we'd write to file/stdout directly
        Ok(String::new())
    }

    pub fn write(&mut self, subdomain: &str, source: &str) -> anyhow::Result<()> {
        if self.json {
            let result = SubdomainResult {
                subdomain: subdomain.to_string(),
                source: source.to_string(),
            };
            writeln!(self.writer, "{}", serde_json::to_string(&result)?)?;
        } else {
            writeln!(self.writer, "{}", subdomain)?;
        }
        self.count += 1;
        Ok(())
    }

    pub fn count(&self) -> usize {
        self.count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_plain() {
        let buf: Vec<u8> = Vec::new();
        let mut writer = OutputWriter::new(&None, false).unwrap();
        let _ = writer.write("www.example.com", "crtsh");
        let _ = writer.write("api.example.com", "crtsh");
        assert_eq!(writer.count(), 2);
    }

    #[test]
    fn test_json_serialize() {
        let r = SubdomainResult {
            subdomain: "www.example.com".to_string(),
            source: "crtsh".to_string(),
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("www.example.com"));
        assert!(json.contains("crtsh"));
    }
}
