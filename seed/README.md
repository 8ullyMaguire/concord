# GitHub issue allowlist

`github_repos.json` is the checked-in source universe for `concord-cli githubissues --sync`.
An empty list is a deliberate "not configured" state: the job reports
`skipped=no_repos_configured` and writes nothing. It never falls back to GitHub search.

Each entry names the Concord project that owns the mirrored issues and one public repository:

```json
[
  { "project": "ascend", "repo": "owner/repository" }
]
```

Bounds, enforced in the CLI verb:

- at most 10 repositories and 100 issues per repository per run;
- only public open issues, newest first; no comments, no private repos, no author emails;
- a repository that asks for a pause is counted as `deferred`, not `failed`;
- cap exhaustion is printed as `cap_reached=N` rather than silently widening the list.

Pilot with one entry and `--limit 20 --dry-run` before allowing the weekly sync to write.
