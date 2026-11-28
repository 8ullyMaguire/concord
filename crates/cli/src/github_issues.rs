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

/// One checked-in source: the Concord project that owns the issues, and its public repository.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct RepoEntry {
    pub project: String,
    pub repo: String,
}

/// Parse the checked-in allowlist. An empty list means "not configured", never "search everything".
pub fn parse_allowlist(text: &str) -> Result<Vec<RepoEntry>, serde_json::Error> {
    serde_json::from_str(text)
}

/// Run one read-only mirror pass. Prints exactly one report line.
///
/// # Errors
/// Database or configuration failures that make the pass meaningless. A single bad repository is
/// counted as `failed` and the pass continues.
pub(crate) async fn run(pool: &sqlx::PgPool, args: &crate::Args) -> anyhow::Result<()> {
    const MAX_REPOS: usize = 10;
    const MAX_ISSUES: usize = 100;

    let path = args
        .value("file")
        .unwrap_or("seed/github_repos.json")
        .to_string();
    let text = std::fs::read_to_string(&path)
        .map_err(|error| anyhow::anyhow!("cannot read {path}: {error}"))?;
    let repos = parse_allowlist(&text)
        .map_err(|error| anyhow::anyhow!("cannot parse {path}: {error}"))?;
    let mut report = Report::default();
    if repos.is_empty() {
        report.skipped = 1;
        println!("{report}");
        return Ok(());
    }
    if repos.len() > MAX_REPOS {
        report.cap_reached = repos.len() - MAX_REPOS;
    }
    let dry_run = args.flag("dry-run");
    let limit = args
        .value("limit")
        .and_then(|text| text.parse::<usize>().ok())
        .unwrap_or(MAX_ISSUES)
        .min(MAX_ISSUES);
    let only = args.value("repo").map(str::to_string);
    let fetcher = crate::forge::Fetcher::from_env()
        .map_err(|error| anyhow::anyhow!("cannot build forge fetcher: {error:?}"))?;
    let author = concord_db::github_issues::ensure_system_author(pool).await?;

    for entry in repos.iter().take(MAX_REPOS) {
        if let Some(ref only) = only {
            if &entry.repo != only {
                continue;
            }
        }
        let Some(project) = concord_db::projects::project_by_slug(pool, &entry.project).await? else {
            report.failed += 1;
            eprintln!("githubissues: unknown project slug {}", entry.project);
            continue;
        };
        let repo = match crate::forge::parse_repo_url(&entry.repo) {
            Ok(repo) => repo,
            Err(error) => {
                report.failed += 1;
                eprintln!("githubissues: bad repo {}: {error:?}", entry.repo);
                continue;
            }
        };
        let issues = match fetcher.open_issues(&repo, limit).await {
            Ok(issues) => issues,
            Err(crate::forge::FetchError::RateLimited(error)) => {
                report.deferred += 1;
                eprintln!("githubissues: deferred {}: {error}", entry.repo);
                continue;
            }
            Err(error) => {
                report.failed += 1;
                eprintln!("githubissues: failed {}: {error:?}", entry.repo);
                continue;
            }
        };
        let (owner, repo_name) = repo
            .full
            .split_once('/')
            .unwrap_or((repo.full.as_str(), "unknown"));
        if issues.len() >= limit {
            report.cap_reached += 1;
        }
        for issue in issues {
            let key = public_id(owner, repo_name, issue.number);
            let title = issue.title;
            let body = issue_body(&title, &issue.body, &issue.html_url);
            let status = if issue.state == "open" { "draft" } else { "done" };
            if dry_run {
                match concord_db::github_issues::issue_state(pool, &key).await? {
                    None => report.new += 1,
                    Some((old_title, old_body, old_status))
                        if old_title.as_str() != title.as_str()
                            || old_body.as_str() != body.as_str()
                            || old_status.as_str() != status =>
                    {
                        report.updated += 1
                    }
                    Some(_) => report.unchanged += 1,
                }
                continue;
            }
            match concord_db::github_issues::upsert_issue(
                pool, project.id, author, &key, &title, &body, status,
            )
            .await
            {
                Ok(true) => report.new += 1,
                Ok(false) => report.unchanged += 1,
                Err(error) => {
                    report.failed += 1;
                    eprintln!("githubissues: write failed {key}: {error}");
                }
            }
        }
    }
    println!("{report}");
    Ok(())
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
        let repos = parse_allowlist(r#"[{"project":"ascend","repo":"owner/repo"}]"#).unwrap();
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].project, "ascend");
        assert_eq!(repos[0].repo, "owner/repo");
    }
}
