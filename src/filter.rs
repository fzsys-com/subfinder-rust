//! Subdomain filter: regex include/exclude, dedup, format validation.

use regex::Regex;
use std::collections::HashSet;
use std::sync::Arc;

#[derive(Clone)]
pub struct SubdomainFilter {
    include_regex: Option<Regex>,
    exclude_regex: Option<Regex>,
    base_domain: String,
}

impl SubdomainFilter {
    pub fn new(base_domain: &str, include: Option<&str>, exclude: Option<&str>) -> anyhow::Result<Self> {
        let base_domain = base_domain.trim().to_lowercase();
        Ok(Self {
            include_regex: include.and_then(|r| Regex::new(r).ok()),
            exclude_regex: exclude.and_then(|r| Regex::new(r).ok()),
            base_domain,
        })
    }

    /// Validate a subdomain: must be valid format, match base domain, pass regex filters.
    pub fn validate(&self, subdomain: &str) -> bool {
        let subdomain = subdomain.trim().to_lowercase();

        // Basic format: must be a valid DNS name
        if subdomain.is_empty() || subdomain.len() > 253 {
            return false;
        }
        for part in subdomain.split('.') {
            if part.is_empty() || part.len() > 63 {
                return false;
            }
            if part.chars().any(|c| !c.is_ascii_alphanumeric() && c != '-') {
                return false;
            }
            if part.starts_with('-') || part.ends_with('-') {
                return false;
            }
        }

        // Must be a subdomain of the base domain
        if !subdomain.ends_with(&self.base_domain) {
            return false;
        }

        // Regex filters
        if let Some(ref re) = self.include_regex {
            if !re.is_match(&subdomain) {
                return false;
            }
        }
        if let Some(ref re) = self.exclude_regex {
            if re.is_match(&subdomain) {
                return false;
            }
        }

        true
    }
}

/// Dedup collector for subdomains.
#[derive(Default)]
pub struct SubdomainSet {
    seen: HashSet<String>,
    results: Vec<String>,
}

impl SubdomainSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a subdomain, returns true if it's new.
    pub fn insert(&mut self, subdomain: &str) -> bool {
        let subdomain = subdomain.trim().to_lowercase();
        if self.seen.insert(subdomain.clone()) {
            self.results.push(subdomain);
            true
        } else {
            false
        }
    }

    pub fn len(&self) -> usize {
        self.results.len()
    }

    pub fn is_empty(&self) -> bool {
        self.results.is_empty()
    }

    pub fn into_results(self) -> Vec<String> {
        self.results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_valid_subdomain() {
        let f = SubdomainFilter::new("example.com", None, None).unwrap();
        assert!(f.validate("www.example.com"));
        assert!(f.validate("api.example.com"));
        assert!(f.validate("sub.sub.example.com"));
    }

    #[test]
    fn test_filter_invalid_subdomain() {
        let f = SubdomainFilter::new("example.com", None, None).unwrap();
        assert!(!f.validate("example.org"));
        assert!(!f.validate(""));
        assert!(!f.validate("-bad.example.com"));
        assert!(!f.validate("bad-.example.com"));
        assert!(!f.validate("exa_mple.com"));
    }

    #[test]
    fn test_filter_include_regex() {
        let f = SubdomainFilter::new("example.com", Some(r"^api\."), None).unwrap();
        assert!(f.validate("api.example.com"));
        assert!(!f.validate("www.example.com"));
    }

    #[test]
    fn test_filter_exclude_regex() {
        let f = SubdomainFilter::new("example.com", None, Some(r"static|cdn")).unwrap();
        assert!(f.validate("www.example.com"));
        assert!(!f.validate("static.example.com"));
        assert!(!f.validate("cdn.example.com"));
    }

    #[test]
    fn test_subdomain_set_dedup() {
        let mut s = SubdomainSet::new();
        assert!(s.insert("www.example.com"));
        assert!(s.insert("API.example.com"));
        assert!(!s.insert("www.example.com"));
        assert!(!s.insert("api.example.com"));
        assert_eq!(s.len(), 2);
    }
}
