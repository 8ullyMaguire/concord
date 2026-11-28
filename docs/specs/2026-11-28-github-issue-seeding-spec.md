# Spec — GitHub issue seeding and a model pair prior

Date: 2026-11-28
Status: PROPOSED → implementation follows `docs/plans/2026-11-28-github-issue-seeding.md`
Owner decisions: recorded 2026-11-28 via `clarify`.

## Outcome

Give a Concord project a first, honest body of candidate work by mirroring open issues from a small, checked-in allowlist of GitHub repositories; keep that corpus fresh with a weekly read-only sync; and use a fast local judge to bias *which feature pairs humans are asked to compare*, without ever writing synthetic votes.

## Owner decisions (not to re-litigate)

| Fork | Decision | Rejected |
|---|---|---|
| Weekly job authority | Read-only mirror into Concord. Never write issue state back to GitHub. | Write-back / Concord-local-only. |
| Model output | Pair-selection prior only. No synthetic votes in `pairwise_votes`. | Fake votes; a public "model pick" shelf. |
| Source universe | Curated allowlist in the repo. | GitHub search for `stars:>=100`; mixed search queue. |
| Imported-issue credit | Provenance tag only; no trust or contribution credit. | Counting imports as contributions. |

The earlier "100 stars" idea is explicitly **not** the selector. Stars are popularity, not relevance, and a search would pull thousands of stale issues from famous repos.

## Measured baseline (2026-11-28)

- Live feature origins: `import 2471`, `api 1904`, `unknown 1893`. Import is already the largest origin; provenance must stay visible.
- Live pairwise votes: 2. Adding thousands of synthetic judgments would swamp all real signal; the prior must not be a vote.
- `features.public_id` is `NOT NULL UNIQUE` — the natural idempotency key for `github:{owner}/{repo}#{number}`.
- `features.origin` already carries provenance; `statsnapshot` reports the `import`/`api`/`unknown` split.
- `concord-cli healthsync --fetch` and `concord-rs-healthsync.timer` already fetch GitHub/Forgejo repository data hourly with a shared token (`CONCORD_FORGE_TOKEN`) and a `deferred`/`failed`/`skipped` counter vocabulary. Reuse the client and the timer shape; do not add a second forge client or scheduler.
- `/votes/next` uses `concord_db::feed_reads::next_pair`: closest unjudged pair by `abs(elo_r difference)`, O(n²) over comparable features, with no prior input today.
- Release linking on this host took 36m44s; a weekly importer must be a CLI verb, not a new always-on service.

## Source universe and bounds

These are binding before any fetch code:

| Bound | Value |
|---|---|
| Source universe | Checked-in `seed/github_repos.json` allowlist of `{project, repo}` objects. Empty list means "nothing configured", not "search everything". |
| Pilot size | One repository, at most 20 open issues, explicit `--repo owner/repo --limit 20`. |
| Full cap | At most 10 repositories and 100 issues per repository per run. |
| Shortfall rule | When a cap stops the run, report `cap_reached=<n>` explicitly. Never silently widen the allowlist or the cap. |
| Private-data boundary | Public open issues only. No comments, no private repos, no issue authors' emails; store title, body, HTML URL, issue number and sync time. |

An issue is mirrored as a `features` row with `status='draft'` when open and `status='done'` when closed. In this codebase `draft` **is** in `feed_reads::COMPARABLE`, so open imports deliberately join the same arena pool as other candidates; that is how they provide initial comparisons. `done` is outside the comparable set. Imported rows get `origin='import.github'` and a dedicated system author (`username='system.github'`, `trust_level=0`, no guest flag). No audit row that would make the import look like a human `create_feature`.

## Weekly sync

One CLI verb `githubissues --sync`, one tracked oneshot unit + weekly timer, prepared beside the other deploy units but **not installed in this session**. The sync:

1. reads the allowlist;
2. fetches only open issues, newest-first, capped;
3. upserts on `public_id`; an unchanged issue is not rewritten;
4. mirrors GitHub's `state` into the feature's status only as far as `draft` (open) and `archived` (closed) — no write-back;
5. reports `new`, `updated`, `unchanged`, `deferred`, `failed`, `skipped`, `cap_reached` on one line.

`deferred` means GitHub asked for a pause (403/429 with a rate-limit message), matching `healthsync`. A second run over identical data must report `new=0 updated=0 unchanged=N`. "on but unconfigured" (empty allowlist) reports `skipped=no_repos_configured` and queues nothing.

## Pair prior

The prior is evidence about **pair order**, never about outcome authority:

- stored in the existing `feature_evidence` table, not a new votes table: `kind='model_prior'`, `feature_id=winner`, `ref_id=loser`, plus a new nullable `detail jsonb` column carrying `judge`, `confidence`, `prompt_version`, `created_by`;
- produced by `modelpriors --sync` over candidate pairs, with a deterministic `heuristic.v1` local judge as the shipped default and an optional OpenAI-compatible URL flag for a future small model;
- consumed only by `next_pair` as a tie-break bias: a confident prior reduces the effective Elo distance of that pair, so close pairs with a prior are shown earlier. No prior ⇒ byte-identical old order;
- the judge's guess is labelled by `judge` and `confidence` in the stored detail. It is never rendered as consensus and never changes `elo_r`, `pairwise_votes`, reputation or trust.

No model is installed in this change. Adopting a specific local model remains a separate decision requiring host measurement and a labelled pair evaluation with hard negatives.

## Non-goals

- No GitHub write-back, issue creation, labelling, commenting or closing.
- No star-threshold discovery, no issue comments, no private repos.
- No synthetic votes, no Elo updates from model output.
- No deploy/install of the new timer or config in this session.
- No UI shelf for model suggestions.
- No trust or contribution credit for imported issues.

## Verification

Each milestone has a command and expected output in the plan. The acceptance set is:

- pure id/body and prior-scoring tests RED→GREEN→mutation RED;
- a fake forge serves issues and the same run twice reports `new=N` then `unchanged=N`;
- an unconfigured allowlist produces `skipped=no_repos_configured` and zero writes;
- a prior changes `next_pair`'s chosen pair on a controlled fixture, and removing the prior restores the old pair;
- `cargo check --offline -p concord-cli -p concord-db -p concord-app -p concord-web` exits 0;
- full gate and e2e suites remain explicitly unrun on this host.

## Risks

- GitHub rate limits: mitigated by the capped allowlist, the existing token, and `deferred` counters.
- Imported UGC: attribution and a source URL are stored on the row; no public score is shown for imported issues.
- Pair prior bias: only affects presentation order; confidence and judge are stored, and humans can still vote either way.
- Schema drift: `detail jsonb` is added through the numbered migration list, not by hand.
