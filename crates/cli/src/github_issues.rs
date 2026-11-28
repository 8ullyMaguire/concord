//! Mirroring open GitHub issues into verified draft features.
//!
//! Identity and body shaping live here as pure functions so the writer can be tested
//! without a forge or a database.

/// Stable, namespaced identity for a public GitHub issue.
pub fn public_id(owner: &str, repo: &str, number: u64) -> String {
    format!("github:{owner}/{repo}#{number}")
}

/// Store the source URL and the issue text; no comments or private metadata.
pub fn issue_body(title: &str, body: &str, html_url: &str) -> String {
    format!("Imported open issue: {title}\n\nSource: {html_url}\n\n{body}")
}

/// One run's counters. All seven are printed so a quiet week cannot look like a failed job.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub new: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub deferred: usize,
    pub failed: usize,
    pub skipped: usize,
    pub cap_reached: usize,
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "githubissues: new={} updated={} unchanged={} deferred={} failed={} skipped={} cap_reached={}",
            self.new,
            self.updated,
            self.unchanged,
            self.deferred,
            self.failed,
            self.skipped,
            self.cap_reached
        )
    }
}

/// Parse the checked-in allowlist. An empty list means "not configured", never "search everything".
pub fn parse_allowlist(text: &str) -> Result<Vec<String>, serde_json::Error> {
    serde_json::from_str(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_key_is_stable_and_namespaced() {
        assert_eq!(public_id("rust-lang", "rust", 42), "github:rust-lang/rust#42");
        assert_ne!(
            public_id("rust-lang", "rust", 42),
            public_id("rust-lang", "rust", 43)
        );
    }

    #[test]
    fn body_keeps_attribution_and_source_url() {
        let body = issue_body(
            "Fix parser",
            "Details",
            "https://github.com/rust-lang/rust/issues/42",
        );
        assert!(body.contains("Source: https://github.com/rust-lang/rust/issues/42"));
        assert!(body.contains("Details"));
    }

    #[test]
    fn report_names_every_counter() {
        let text = Report::default().to_string();
        for key in [
            "new=",
            "updated=",
            "unchanged=",
            "deferred=",
            "failed=",
            "skipped=",
            "cap_reached=",
        ] {
            assert!(text.contains(key), "missing {key} in {text}");
        }
    }

    #[test]
    fn empty_allowlist_configures_nothing() {
        assert_eq!(parse_allowlist("[]").unwrap().len(), 0);
        let repos = parse_allowlist("[\"owner/repo\"]").unwrap();
        assert_eq!(repos, vec!["owner/repo".to_string()]);
    }
}
