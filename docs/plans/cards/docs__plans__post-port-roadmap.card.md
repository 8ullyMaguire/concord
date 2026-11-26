# docs/plans/post-port-roadmap.md — plan card

Source: `docs/plans/post-port-roadmap.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

The port is done (`docs/plans/port-to-profile.md`, rows 1–13). This file is the first post-port roadmap, and it is a **mapping**, not
> swallowed by a `.catch` or `getOrNull`). `scripts/parity/api_paths.py` is now a gate layer for that class, `duplicates_e2e` runs
> against PostgreSQL for the first time, and `scripts/parity/probe_claim_button.py` covers the claim path that had no test.
> 1 adopted as baseline, 0 already recorded` · `routes: all 13 answered`), `pytest tests/e2e/harness_selftest_test.py` → `14 passed`, and CI
> A critical review of the product as it now stands, with what I would do differently, is `docs/reviews/2026-11-14-from-scratch-review.md`.
> `docs/reviews/2026-11-15-implementation-critique.md` — found the implementation debt that this roadmap cannot express
> `docs/plans/refactor-roadmap.md`, and **that file's status table is the ledger for it** — this one stays closed at rows
Measured 2026-11-14 against `crates/` on `port-rust` and the live instance (`73 projects`, `638 → 88 users` after reconciliation).
| 3 | **Project DNA / dedupe / merge suggestion / canonical election** | **PARTIAL** | Alternatives arenas rank competitors inside one project (`crates/db/src/alternatives.rs`); `features` dedupe is title-based; a merge request route and `merge_e2e` exist | No cross-project fingerprint, no clustering suggestion, no instance-level canonical election |
| 7 | **Problem spaces** (a layer above projects, community-ranked within) | **PARTIAL** | `crates/db/src/taxonomy.rs` — tags, proposals ratified by quorum, and `completeness` | Tags are a flat vocabulary, not a space with a canonical / alternative / emerging ordering across projects |
**Step 6 — the shape of the code.** This step outgrew this file and has its own ledger: **`docs/plans/refactor-roadmap.md`** (eight
`docs/reviews/2026-11-15-implementation-critique.md` carrying the numbers and `docs/adr/0014-the-app-layer-is-split-by-surface.md`

## Copy-pasteable code / commands

pub enum Stage { Seed, Sprout, Mature, Dormant, Unknown }

pub struct Signals {
    pub last_commit_age_days: Option<f64>, // None = no repository, or a repository never committed to
    pub health_score: Option<f64>,         // None = nothing measured
    pub features_shipped: i64,
    pub age_days: f64,
}

pub struct Verdict { pub stage: Stage, pub because: &'static str }

$ cargo test -p concord-ranking lifecycle
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 28 filtered out
$ cargo test -p concord-ranking
test result: ok. 40 passed; 0 failed        (+ 3 golden, + 2 health golden)

$ curl -s https://concord.polarisocial.xyz/api/v1/projects | python3 -c '…'
73 projects  Counter({'seed': 61, 'sprout': 12})

## Verification command and expected output

> **Status 2026-11-15 (third pass, measured on `6761349`).** The review's ten engineering items are **all done**: migrations with
> the feature edit route; `make gate` + CI; `archived` as a declaration; the frontend on one client (4 `fetch` sites left in 39 files, all
> swallowed by a `.catch` or `getOrNull`). `scripts/parity/api_paths.py` is now a gate layer for that class, `duplicates_e2e` runs
> against PostgreSQL for the first time, and `scripts/parity/probe_claim_button.py` covers the claim path that had no test.
> **Gate, measured 2026-11-15 at the end of the third pass:** `make gate` → `gate: PASS` on its own scratch database (`migrate: 1 applied,
> `a1827de` fixed the gate's last illegible failure: with neither `CONCORD_TEST_DSN` nor `DATABASE_URL` set it used to surface as six
> `NotPresent` panics from `-p concord-db --test store` instead of naming the missing variable.
| 1 | **Project lifecycle stages** (seed / sprout / mature / dormant / archived) | **SHIPPED** | `concord_ranking::lifecycle` (one test per rule, incl. the absence rules) · on the wire and the page: `/api/v1/projects` `stage`, project header badge, `/projects` · live `seed 29 · sprout 28 · unknown 16` | `mature` is unreachable because no project's measured health clears 0.6, and `dormant` needs 90 measured days (longest is 75.5). Both are measurements, not missing code |
| 10 | **Federated reputation / skill graph / web of trust** | **PARTIAL** | `trust_grants` + `trust_config.max_level` (a ceiling, refusal not clamp); votes weighted by Glicko-2 reputation with an age gate | Portability across instances (ActivityPub-shaped), a skill graph over *what* a person does, and endorsements as a web |
Gate: `cargo test -p concord-ranking`, with one test per rule, including the absence rules.
Gate: `probe_pages.py` + `probe_project_segments.py` + the six browser suites, because a new field on a public shape is exactly what
closest is X". This is idea 2's missing half and it reuses `concord-finder` rather than adding a recommender. Gate: a differential
never inferred. Gate: probe + page check, and a refusal test (an undeclared project renders *nothing*, not "unknown 0").
measured activity and lists them for adoption, with notification. Gate: the sweep against a fixture project aged forward, asserting
without a database, so the rule can be proved by a unit test instead of by a page.
never read" are the same `None` in `last_commit_age_days`, so nothing-shipped always fell to `Seed`. The first test written for the
That is the whole reason the enum has an `Unknown` at all, and it was invisible until a test tried to reach it.
rules. Gate:
$ cargo test -p concord-ranking lifecycle
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 28 filtered out

## RED/GREEN evidence

> `synced 16, deferred 7, failed 16`, where the seven deferred are GitHub's anonymous 60/h budget, and enumerating the operator's GitHub
> server failed), so the 16 projects hosted there cannot be re-measured until it returns; `dormancysweep` counts them aloud as
> 1 adopted as baseline, 0 already recorded` · `routes: all 13 answered`), `pytest tests/e2e/harness_selftest_test.py` → `14 passed`, and CI
> green on `7106b87` (`43757525185`), `a1827de` (`43757764235`) and `64cb134` (`43766353299`).
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 28 filtered out
test result: ok. 40 passed; 0 failed        (+ 3 golden, + 2 health golden)
turned the suite red on `ninety_days_without_a_commit_is_dormant` and the file was restored byte-identical.
corpus that checks three quarters of itself and reports green. Recording against a nonexistent previous (`--previous /tmp/no-such.json`)
tests failed against a correct page, because that script does not run on `/projects`. The badge belongs in `stage_badge()` in
lifecycle_e2e        8 passed in 2.94s
feature_e2e         15 passed · milestones_e2e 5 · rank_links_e2e 4 · audit_e2e 11
consensus_e2e       15 passed · project_panels_e2e 26
