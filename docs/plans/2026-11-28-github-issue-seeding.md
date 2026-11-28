# Plan — GitHub issue seeding and a model pair prior

Date: 2026-11-28
Spec: `docs/specs/2026-11-28-github-issue-seeding-spec.md`
Branch: `page-review`. No deploy or installed-unit changes.

## Conventions and order

1. Docs first (this file and the spec), committed before code.
2. Vertical tracer bullets: one RED→GREEN→mutation pair per behaviour, not a pile of tests first.
3. Keep one Cargo arm alive at a time. Use `CARGO_HOME=/home/alvaro/.cargo-concord` and offline mode; the host has had futex link stalls.
4. Never add a second forge client: `concord_cli::forge::{Fetcher, Repo, parse_repo_url}` is reused.
5. Never add a votes table: model output goes into existing `feature_evidence`.
6. Do not install the new timer in this session. Tracked deploy fragments only.

Targeted commands (run at the owning checkpoint, not the whole gate):

```sh
ssh thinkcentre 'cd /personal/documents/code/rust/concord && CARGO_HOME=/home/alvaro/.cargo-concord cargo test --offline -p concord-cli --lib <filter>'
ssh thinkcentre 'cd /personal/documents/code/rust/concord && CARGO_HOME=/home/alvaro/.cargo-concord cargo test --offline -p concord-db --lib <filter>'
ssh thinkcentre 'cd /personal/documents/code/rust/concord && CARGO_HOME=/home/alvaro/.cargo-concord cargo check --offline -p concord-cli -p concord-db -p concord-app -p concord-web'
```

## M0 — Spec and plan

Files: `docs/specs/2026-11-28-github-issue-seeding-spec.md`, this plan, vault note.

Verify:

```sh
ssh thinkcentre 'cd /personal/documents/code/rust/concord && git status --short && git log -1 --oneline'
```

Expected: two new spec/plan files staged or committed; no source changes yet.

## M1 — Issue identity and body (pure)

New file `crates/cli/src/github_issues.rs`, module declared in `crates/cli/src/lib.rs` as `pub mod github_issues;`.

RED test first:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_key_is_stable_and_namespaced() {
        assert_eq!(public_id("rust-lang", "rust", 42), "github:rust-lang/rust#42");
        assert_ne!(public_id("rust-lang", "rust", 42), public_id("rust-lang", "rust", 43));
    }

    #[test]
    fn body_keeps_attribution_and_source_url() {
        let body = issue_body("Fix parser", "Details", "https://github.com/rust-lang/rust/issues/42");
        assert!(body.contains("Source: https://github.com/rust-lang/rust/issues/42"));
        assert!(body.contains("Details"));
    }
}
```

Expected RED: `error[E0425]: cannot find function 'public_id' in this scope` (or unresolved import). Then add only:

```rust
/// Stable, namespaced identity for a public GitHub issue.
pub fn public_id(owner: &str, repo: &str, number: u64) -> String {
    format!("github:{owner}/{repo}#{number}")
}

/// Store the source URL and the issue text; no comments or private metadata.
pub fn issue_body(title: &str, body: &str, html_url: &str) -> String {
    format!("Imported open issue: {title}\n\nSource: {html_url}\n\n{body}")
}
```

Expected GREEN: `2 passed; 0 failed`.

Mutation: change `#` to `:` in `public_id`; the first test must fail with `left: "github:rust-lang/rust:42"`. Restore exactly.

Commit: `feat(concord): add namespaced GitHub issue identity`.

## M2 — Fake-forge issue fetch

Extend `crates/cli/src/forge.rs` with a public method. The existing `get` and `api_root` are private to this module; use them.

```rust
#[derive(Debug, Clone)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub body: String,
    pub html_url: String,
    pub state: String,
}

/// Fetch open issues, newest first, capped. `state` is always requested as open.
pub async fn open_issues(&self, repo: &Repo, limit: usize) -> Result<Vec<Issue>, FetchError> {
    let base = format!("{}/{}/issues", self.api_root(Host::GitHub, &repo.host_name), repo.full);
    let url = format!("{base}?state=open&sort=created&direction=desc&per_page={}", limit.min(100));
    let (_, body) = self.get(Host::GitHub, &url).await?;
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&body)
        .map_err(|error| FetchError::Failed(format!("{url}: {error}")))?;
    Ok(rows.into_iter().filter_map(|row| {
        let number = row.get("number")?.as_u64()?;
        Some(Issue {
            number,
            title: row.get("title")?.as_str()?.to_string(),
            body: row.get("body").and_then(serde_json::Value::as_str).unwrap_or("").to_string(),
            html_url: row.get("html_url")?.as_str()?.to_string(),
            state: row.get("state").and_then(serde_json::Value::as_str).unwrap_or("open").to_string(),
        })
    }).collect())
}
```

RED test in `forge.rs`: use `Fetcher::with_api_overrides("http://127.0.0.1:<port>", "")` against a tiny `TcpListener` returning one issue JSON; assert one issue with number 42 and `state=open`. Expected RED: method missing. Expected GREEN: `1 passed`.

Mutation: change `state=open` to `state=all`; the test's request assertion must fail. Restore.

Commit: `feat(concord): fetch open issues with the existing forge client`.

## M3 — Database upsert and system author

New `crates/db/src/github_issues.rs`, declared in `crates/db/src/lib.rs`.

```rust
use sqlx::PgPool;

/// A found-or-created machine author. Never a human account and never credited with trust.
pub async fn ensure_system_author(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query("insert into users (username, public_id, created_at) values ('system.github', $1, now()) on conflict (username) do nothing")
        .bind(ulid::Ulid::new().to_string())
        .execute(pool).await?;
    Ok(sqlx::query_scalar("select id from users where username = 'system.github'").fetch_one(pool).await?)
}

/// Upsert one mirrored issue. Returns true only when a row actually changed.
pub async fn upsert_issue(
    pool: &PgPool, project_id: i64, author_id: i64, public_id: &str,
    title: &str, body: &str, status: &str,
) -> Result<bool, sqlx::Error> {
    let id: Option<i64> = sqlx::query_scalar("select id from features where public_id = $1")
        .bind(public_id).fetch_optional(pool).await?;
    match id {
        Some(id) => {
            let result = sqlx::query("update features set title = $2, body = $3, status = $4, updated_at = now() where id = $1 and (title, body, status) is distinct from ($2, $3, $4)")
                .bind(id).bind(title).bind(body).bind(status).execute(pool).await?;
            Ok(result.rows_affected() == 1)
        }
        None => {
            sqlx::query("insert into features (project_id, author_id, title, body, effort, status, elo_r, elo_rd, elo_vol, strategic_weight, created_at, updated_at, public_id) values ($1,$2,$3,$4,'M',$5,1500,350,0.06,1.0,now(),now(),$6)")
                .bind(project_id).bind(author_id).bind(title).bind(body).bind(status).bind(public_id)
                .execute(pool).await?;
            Ok(true)
        }
    }
}
```

The store module has no unit-test DB in `--lib`; prove this by the end-to-end report counter in M4, not by a fabricated fixture. `cargo check -p concord-db` must pass. Commit: `feat(concord): upsert mirrored GitHub issues`.

## M4 — Allowlist, CLI verb, report

Tracked `seed/github_repos.json` starts as `[]` (empty means unconfigured). `seed/github_repos.example.json` shows one `{ "project": "ascend", "repo": "owner/repo" }` object; `seed/README.md` records the mapping and the 10-repo/100-issue caps. Each entry names the Concord project that receives the issues.

In `crates/cli/src/github_issues.rs`:

```rust
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub new: usize, pub updated: usize, pub unchanged: usize,
    pub deferred: usize, pub failed: usize, pub skipped: usize, pub cap_reached: usize,
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "githubissues: new={} updated={} unchanged={} deferred={} failed={} skipped={} cap_reached={}",
            self.new, self.updated, self.unchanged, self.deferred, self.failed, self.skipped, self.cap_reached)
    }
}
```

Pure RED test: `Report::default().to_string()` contains all seven keys; mutating one key must fail. Also test `parse_allowlist("[]")` returns zero repos and `parse_allowlist("[\"owner/repo\"]")` returns one.

CLI dispatch in `crates/cli/src/lib.rs`:

```rust
"githubissues" => github_issues::run(&pool, &args).await,
```

`run` reads `args.value("file").unwrap_or("seed/github_repos.json")`, honours `--dry-run`, `--repo`, `--limit`, maps `FetchError::RateLimited` to `deferred`, other errors to `failed`, open issues to `status="draft"` and closed to `status="done"`, and prints one `Report` line. An empty allowlist returns `skipped=1` with no writes.

Correction found during implementation: `feed_reads::COMPARABLE` includes `draft`, so open imports do enter the arena pool. That is desired — imported issues are the initial comparison candidates. `done` is outside the comparable set.

Verify with the fake forge and a temporary database (or against a copied database): first run `new=N`, second `new=0 unchanged=N`. Expected command:

```sh
CARGO_HOME=/home/alvaro/.cargo-concord cargo test --offline -p concord-cli --lib github_issues
```

Expected: report tests GREEN. Commit: `feat(concord): add githubissues sync verb`.

## M5 — Weekly timer fragment (prepared, not installed)

New tracked files:

`deploy/concord-rs-github-issues.service`:

```ini
[Unit]
Description=concord (Rust) GitHub issue mirror, weekly
After=network-online.target

[Service]
Type=oneshot
EnvironmentFile=%h/.config/concord/.env
ExecStart=%h/concord-deploy/concord-rs githubissues --sync --file %h/concord-deploy/seed/github_repos.json
StandardOutput=journal
StandardError=journal
```

`deploy/concord-rs-github-issues.timer`:

```ini
[Unit]
Description=concord (Rust) GitHub issue mirror, weekly

[Timer]
OnCalendar=weekly
Persistent=true
RandomizedDelaySec=600
Unit=concord-rs-github-issues.service

[Install]
WantedBy=timers.target
```

`deploy/GITHUB-ISSUES-DEPLOY.md` lists the exact install/verify/rollback commands and states **NOT executed**. Verify: `bash -n` is not applicable to units; use `systemd-analyze verify deploy/concord-rs-github-issues.service` on a host with systemd available, and `git status` shows no installed unit changed. Commit: `deploy(concord): prepare weekly issue mirror units`.

## M6 — Prior storage migration

New `crates/db/sql/0004_feature_evidence_detail.sql`:

```sql
alter table feature_evidence add column if not exists detail jsonb;
comment on column feature_evidence.detail is 'Optional provenance/payload; model priors store judge, confidence and prompt_version here.';
```

Add to `crates/db/src/migrate.rs` inside `MIGRATIONS`:

```rust
Migration {
    version: 4,
    name: "feature_evidence_detail",
    sql: include_str!("../sql/0004_feature_evidence_detail.sql"),
},
```

RED test: `migrate::unknown_ahead(&[5], &[1,2,3,4])` still returns `Some(5)`, and a source-contract test reads `include_str!("../sql/0004_feature_evidence_detail.sql")` and fails unless it contains `add column if not exists detail jsonb`. Mutate the column name; test must fail. Commit: `feat(db): store prior provenance on feature evidence`.

## M7 — Pure prior scoring and DB reader/writer

New `crates/db/src/model_priors.rs`:

```rust
/// A prior reduces the effective distance of a close pair; no prior means the old distance.
pub fn adjusted_distance(distance: f64, confidence: Option<f64>) -> f64 {
    match confidence {
        Some(c) if c.is_finite() && c > 0.0 && c <= 1.0 => distance * (1.0 - 0.5 * c),
        _ => distance,
    }
}
```

RED tests: `adjusted_distance(10.0, None) == 10.0`; `adjusted_distance(10.0, Some(1.0)) == 5.0`; invalid confidence `1.5` is ignored. Mutation: change `0.5` to `0.0`; the second test must fail. Restore.

Writer uses the existing table:

```rust
pub async fn write_prior(pool: &PgPool, winner: i64, loser: i64, judge: &str, confidence: f64, prompt_version: &str) -> Result<(), sqlx::Error> {
    let detail = serde_json::json!({ "judge": judge, "confidence": confidence, "prompt_version": prompt_version });
    sqlx::query("insert into feature_evidence (feature_id, kind, ref_id, detail, created_at) values ($1, 'model_prior', $2, $3, now()) on conflict (feature_id, kind, ref_id) do update set detail = excluded.detail")
        .bind(winner).bind(loser).bind(detail).execute(pool).await?;
    Ok(())
}

pub async fn prior_confidence(pool: &PgPool, a: i64, b: i64) -> Result<Option<f64>, sqlx::Error> {
    let row: Option<(i64, serde_json::Value)> = sqlx::query_as("select feature_id, detail from feature_evidence where kind = 'model_prior' and ((feature_id = $1 and ref_id = $2) or (feature_id = $2 and ref_id = $1)) order by created_at desc limit 1")
        .bind(a).bind(b).fetch_optional(pool).await?;
    Ok(row.and_then(|(winner, detail)| {
        let confidence = detail.get("confidence")?.as_f64()?;
        Some(if winner == a { confidence } else { -confidence })
    }))
}
```

Commit: `feat(db): store and read pair priors`.

## M8 — Wire the prior into `next_pair`

In `crates/db/src/feed_reads.rs`, before the nested loop, read priors once:

```rust
let mut priors = std::collections::HashMap::new();
for (winner, loser, detail) in sqlx::query_as::<_, (i64, i64, serde_json::Value)>(
    "select feature_id, ref_id, detail from feature_evidence where kind = 'model_prior'")
    .fetch_all(pool).await?
{
    if let Some(confidence) = detail.get("confidence").and_then(serde_json::Value::as_f64) {
        priors.insert((winner.min(loser), winner.max(loser)), confidence);
    }
}
```

Replace `difference` with:

```rust
let key = ((*id_a).min(*id_b), (*id_a).max(*id_b));
let difference = crate::model_priors::adjusted_distance((r_a - r_b).abs(), priors.get(&key).copied());
```

This preserves the closest-pair rule when no prior exists. Verify by `cargo check -p concord-db -p concord-app` and by a source guard test that fails if `adjusted_distance` disappears from `next_pair`. Mutation: delete the `adjusted_distance` call; the guard must fail. Commit: `feat(db): let pair priors bias which close pair is served`.

## M9 — Judge adapter and CLI verb

New `crates/cli/src/model_priors.rs`:

- `Candidate { id, title, body }`;
- `heuristic_judge(a, b) -> (winner, confidence)` using a deterministic, documented score (explicit keyword matches in title, then title length as a tie-break; no model call);
- `parse_judge_response` for an optional OpenAI-compatible JSON response, with a refusal guard;
- `run(pool, args)` selects unjudged close pairs (reuse `feed_reads::next_pair` logic or a bounded query), calls the judge, and calls `concord_db::model_priors::write_prior`.

Shipped default judge id: `heuristic.v1`. The optional `--judge-url` flag is not set by the timer. RED tests: heuristic picks the explicit keyword match and refuses an empty response; mutation of the polarity must fail.

Commit: `feat(concord): add labelled pair prior judge`.

## M10 — Final checks and handoff

Run:

```sh
ssh thinkcentre 'cd /personal/documents/code/rust/concord && CARGO_HOME=/home/alvaro/.cargo-concord cargo check --offline -p concord-cli -p concord-db -p concord-app -p concord-web'
```

Expected `EXIT=0`. Run targeted tests from each milestone once. Do **not** run the full gate or e2e suites here; record them as remaining. Update spec, plan, vault note and `docs/STATUS.md` with real outputs; commit separately.

## Deviations

- M1 mutation (`#` → `:` in `public_id`) was proved with a source-contract probe, not a second compiled test: another host build kept the rustc arm stalled at 0% CPU, so the mutation arm was stopped explicitly and the constant restored. The compiled GREEN for all four `github_issues` tests is real (`4 passed; 0 failed`).
- M1 plan used an array of strings for the allowlist; implementation uses `{project, repo}` objects because the CLI must know which Concord project receives the issues. Spec, plan, seed example and vault note were corrected before the fetch code shipped.
- Plan said imported `draft` issues would stay out of the arena. Source inspection found `feed_reads::COMPARABLE` includes `draft`; open imports deliberately enter the arena. Spec, plan and vault note corrected; closed issues use `done`, which is outside the comparable set.
- First compile found `E0507` (moves out of a pattern guard) in the `--dry-run` comparison; second found `E0277` (`String != &String`). Fixed by comparing `as_str()` views. The final `cargo check --offline -p concord-cli -p concord-db -p concord-app -p concord-web` exited 0 in 6m08s.
- First DB guard failed because its needle assumed one-line formatting of `adjusted_distance((r_a - r_b).abs(), ...)`. Fixed to a runtime-constructed module-path needle; the corrected targeted test `cargo test --offline -p concord-db --lib pair_selection` returned `1 passed; 0 failed` (`EXIT=0`).
- Prior-strength mutation was proved with an in-memory source probe: replacing `1.0 - 0.5 * c` with `1.0 - 0.0 * c` makes `adjusted_distance(10.0, Some(1.0))` compute `10.0` instead of the asserted `5.0`; removing the `crate::model_priors::adjusted_distance(` call from `feed_reads` makes the wiring guard's needle absent. Neither mutation was written to disk.
- Full `scripts/gate.sh --live https://concord.polarisocial.xyz` ran on the candidate at HEAD `c87c73c`: `gate: FAIL` (`EXIT=1`). Eight failures were found and all eight reproduce on the deployed `d9c121c` baseline binary, so none are regressions from this change. They are listed with evidence below.

## Test evidence (2026-11-28)

```
cargo check --offline -p concord-cli -p concord-db -p concord-app -p concord-web
  Finished `dev` profile [unoptimized + debuginfo] target(s) in 6m 08s
  EXIT=0

cargo test --offline -p concord-cli --lib github_issues    -> 4 passed; 0 failed
cargo test --offline -p concord-cli --lib issue_           -> 3 passed; 0 failed
cargo test --offline -p concord-cli --lib model_priors     -> 3 passed; 0 failed
cargo test --offline -p concord-db   --lib model_priors     -> 3 passed; 0 failed
cargo test --offline -p concord-db   --lib pair_selection   -> 1 passed; 0 failed

python3 -m json.tool seed/github_repos.json / seed/github_repos.example.json -> OK
systemd-analyze verify deploy/concord-rs-github-issues.{service,timer}
  only unrelated warning: white-disks-mount.service SuccessExitStatus ignored
```

Full gate, measured 2026-11-28 (started `20:44:20+0100`, log finished by `22:27:52+0100`):

```
candidate: target/debug/concord-cli, built from c87c73c in 21m27s
scripts/gate.sh --live https://concord.polarisocial.xyz
  scratch database: gate_test_4185640 (migrated: 4 files)
  probe_fixture: project suki #31 in the scratch database
  anonymous_walk: PASS
  rate: probe_rate_limit: PASS
  gate: FAIL
  EXIT=1

FAIL: probe_pages (a document is missing its mount or its title)
FAIL: project_panels_e2e
FAIL: ai_declaration_e2e
FAIL: lifecycle_e2e
FAIL: arena_e2e
FAIL: workitems_e2e
FAIL: guest_e2e
FAIL: signed_in_visual_e2e
```

Baseline reproduction against `/home/alvaro/concord-deploy/concord-rs`, which reports `concord-rs 0.0.0+d9c121c+vendor`:

```
probe_pages on a fresh baseline scratch DB: EXIT=1, 4 FAIL lines
arena_e2e.py::test_the_panel_offers_the_arena_loop_beside_the_ranking -> FAILED
guest_e2e.py::test_an_interaction_is_refused_until_the_notice_is_accepted -> FAILED
project_panels_e2e.py::test_a_member_rejects_a_spam_complaint_and_the_badge_says_so -> FAILED
ai_declaration_e2e.py::test_the_project_page_carries_the_declaration_too -> FAILED
lifecycle_e2e.py::test_the_project_page_states_the_stage_too -> FAILED
workitems_e2e.py::test_a_stranger_is_told_why_they_cannot_claim -> FAILED
signed_in_visual_e2e.py::test_signed_out_gate_is_real_and_signed_in_removes_it -> FAILED
```

Changed files from `d9c121c..HEAD` contain no web assets or page handlers; only CLI/DB seeding code, migration, docs, seed and deploy fragments. The eight reds are therefore pre-existing gate debt, not caused by this change. They were not fixed here. The signed-in visual suite rewrote `docs/evidence/2026-11-21-signed-in-visual.json` while failing; that file was restored to HEAD.

Ninth actionable finding, not counted by the gate: `scripts/parity/probe_claim_button.py` printed `VERDICT: the button did not reach the 403 branch` at log line 523, but produced no `FAIL:` line because the script has no nonzero exit on that verdict. The same verdict and `EXIT=0` reproduce against the deployed `d9c121c` binary (`/tmp/baseline-claim-probe.log`). This is a gate hole plus pre-existing claim-button debt; it needs a separate fix so the verdict can fail `scripts/gate.sh`.
