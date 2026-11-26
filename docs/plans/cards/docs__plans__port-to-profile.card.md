# docs/plans/port-to-profile.md — plan card

Source: `docs/plans/port-to-profile.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Implements `docs/specs/port-to-profile-spec.md`; the decisions are
`~/code/estate/docs/adr/0011-concord-joins-the-profile.md`. Read those two first.
bill twice (`docs/plans/milestone-consensus.md` records three invented symbols in one draft).
- Adding tests to the **Go** tree moves the counts `scripts/check_doc_numbers.py` gates. Adding
quotes; `grep -cE '^\| [0-9]+ \|' docs/plans/port-to-profile.md` recounts it.
| 10 | S4 moderation, comments, inbox | **Done 2026-11-13** (`b969b26`): four probes 26/26, 27/27, 40/40, 39/39; `e2e.sh` 29 passed; gates 22 and 45 green (`CHECK inbox` exit 0, `CHECK authz` 10/10); `polaris-comments` and `polaris-authz` adopted |
| 11 | S5 stats, feeds, admin binaries | **Done 2026-11-14** (`3ac7f5e`) — corpus `0 shape(s) disagreed of 16 checked, 5 skipped`; `probe_s5_stats` 16/16; `probe_admin_binaries` **69/69** with four controls; three `concord-rs-*` timers declared in `scheduled.toml` (`active = false` until cutover); `CHECK feed-routes: 8 arm(s) passed, 0 failed`. **Dated correction 2026-11-14:** "feed parse" moves to row 12 — the feeds are page routes returning XML, not JSON routes, and `probe_s5_feeds` is that row's gate. Gates 4 and 5 are red for `media.polarisocial.xyz` and not for concord (recorded in the row-11 body below). |
| 13 | P7 cutover | **Done 2026-11-14** — `concord.polarisocial.xyz/api/v1/version` = `{"version":"concord-rs 0.0.0+530ce8f"}` served by the Rust binary under `concord-rs.service`; estate gate 17 `24/24` with concord `reference rust rust ok` and **no `reason`**; `probe_pages.py` 132/132 and `probe_project_segments.py` 86/86 against the live host; PostgreSQL reconciled with the Go's SQLite first (`1114` litter rows deleted, `the two databases agree on every compared table`). Part 77. `deploy/concord-rs.service`, `scripts/parity/reconcile_production.py` |
$ python3 scripts/parity/record.py --seed scripts/parity/seed.txt --out crates/parity/corpus.json
17 shapes -> crates/parity/corpus.json
$ CANDIDATE=http://127.0.0.1:8107 concord-parity --corpus crates/parity/corpus.json
reason in `crates/parity/src/main.rs`: the port reads the column and has no formula here to get wrong,

## Copy-pasteable code / commands

$ python3 scripts/parity/record.py --seed scripts/parity/seed.txt --out crates/parity/corpus.json
17 shapes -> crates/parity/corpus.json
$ CANDIDATE=http://127.0.0.1:8107 concord-parity --corpus crates/parity/corpus.json
/api/v1/projects/concord/audit: status 404 != 200
/api/v1/projects/concord/complaints: status 404 != 200
/api/v1/projects/concord/consensus: status 404 != 200
/api/v1/projects/concord/features: status 404 != 200
/api/v1/projects/concord/features/:id: status 404 != 200
/api/v1/projects/concord/milestones: status 404 != 200
/api/v1/projects/concord/roadmap: status 404 != 200
/api/v1/search?q=arena: status 404 != 200
/api/v1/stats: status 404 != 200
/api/v1/stats/summary: status 404 != 200
10 shape(s) disagreed of 16 checked, 0 skipped

$ CANDIDATE=http://127.0.0.1:8107 concord-parity --corpus crates/parity/corpus.json
/api/v1/projects/concord/audit: status 404 != 200        # S3
/api/v1/projects/concord/consensus: status 404 != 200    # S3
/api/v1/search?q=arena: status 404 != 200                # S5
/api/v1/stats: status 404 != 200                         # S5
/api/v1/stats/summary: status 404 != 200                 # S5
5 shape(s) disagreed of 16 checked, 0 skipped            (from 10)

$ CANDIDATE=http://127.0.0.1:8107 scripts/parity/probe_s2_status.py
BAD file without a token: 405 (want 401) -> null
BAD file a feature: 405 (want 201) -> null
BAD ready without evidence: 404 (want 400) -> "no such route"
BAD the refusal names the evidence: 0 (want 1) -> "no such route"
BAD link a validated complaint: 404 (want 200) -> {"error": {"code": "not_found", ...}}
BAD ready with evidence: 404 (want 200) -> ...
BAD blocked feature reaches ready: 404 (want 200) -> ...
BAD in_progress with an open blocker: 404 (want 400) -> "no such route"
BAD the refusal names the blocker: 0 (want 1) -> "no such route"
BAD unlink the evidence after ready: 404 (want 200) -> ...
BAD in_progress after the evidence was removed: 404 (want 400) -> "no such route"
11 of 11 failed
probe exit=1

## Verification command and expected output

4. the corpus subset with its `expected_change` entries; 5. the Playwright suites that gate it;
- `make verify` and `make gates` run **serially**, never in one shell (`gates` rewrites
- Go and Rust live in one tree during the port. `go build ./...` and `cargo build` must both pass
  Rust tests does not (the script reads Go). Do not add prose test counts for Rust.
Read this table FIRST every turn, before any code. A row is done when its gate ran and its output is
Every row is Done. Rows stay in this table with their commits and gates, because a row is done when its gate ran and its
| # | step | gate — the command that fails if the step is absent |
| 9 | S3 consensus, governance, ledger | **Done 2026-11-13** (`a2ace5d`) — corpus subset green, `probe_s3_api.py` 94/94, estate gate 49 green; `consensus_e2e`/`audit_e2e` moved to row 12 by the dated correction |
| 10 | S4 moderation, comments, inbox | **Done 2026-11-13** (`b969b26`): four probes 26/26, 27/27, 40/40, 39/39; `e2e.sh` 29 passed; gates 22 and 45 green (`CHECK inbox` exit 0, `CHECK authz` 10/10); `polaris-comments` and `polaris-authz` adopted |
| 11 | S5 stats, feeds, admin binaries | **Done 2026-11-14** (`3ac7f5e`) — corpus `0 shape(s) disagreed of 16 checked, 5 skipped`; `probe_s5_stats` 16/16; `probe_admin_binaries` **69/69** with four controls; three `concord-rs-*` timers declared in `scheduled.toml` (`active = false` until cutover); `CHECK feed-routes: 8 arm(s) passed, 0 failed`. **Dated correction 2026-11-14:** "feed parse" moves to row 12 — the feeds are page routes returning XML, not JSON routes, and `probe_s5_feeds` is that row's gate. Gates 4 and 5 are red for `media.polarisocial.xyz` and not for concord (recorded in the row-11 body below). |
| 13 | P7 cutover | **Done 2026-11-14** — `concord.polarisocial.xyz/api/v1/version` = `{"version":"concord-rs 0.0.0+530ce8f"}` served by the Rust binary under `concord-rs.service`; estate gate 17 `24/24` with concord `reference rust rust ok` and **no `reason`**; `probe_pages.py` 132/132 and `probe_project_segments.py` 86/86 against the live host; PostgreSQL reconciled with the Go's SQLite first (`1114` litter rows deleted, `the two databases agree on every compared table`). Part 77. `deploy/concord-rs.service`, `scripts/parity/reconcile_production.py` |
so each slice's gate is "its rows of this list go green" and the remaining rows are visible while it
with the evidence gate and dependency refusal (`docs/REMAINING.md` §44/§46), `crates/ranking`, and the
probe exit=1
probe exit=0
   must not silently undo a decision. The consequence is that the gate on `ready` alone has a hole:
   counting it as evidence would make the gate measure effort, not agreement.
**Correction, dated 2026-11-13 — row 8's gate named the wrong surface.** The gate said
E       AssertionError: Locator expected to be visible
suites cannot pass against an API candidate, so listing them in row 8's gate made row 8 uncloseable

## RED/GREEN evidence

| 8 | S2 ideas, complaints, ranking | **Done 2026-11-13** (`0a32d49`) — corpus subset, `concord-ranking` suite and store tests green; every killable ranking mutation arm killed, the rest proved unobservable (see the dated entry below) |
| 9 | S3 consensus, governance, ledger | **Done 2026-11-13** (`a2ace5d`) — corpus subset green, `probe_s3_api.py` 94/94, estate gate 49 green; `consensus_e2e`/`audit_e2e` moved to row 12 by the dated correction |
| 9b | S3 arena and solutions | **Done 2026-11-13** (`345b132`) — `probe_s3b_arena.py` 20/20 (was 5/20), the negative control at 19/20, corpus still 2 disagreed of 14, ranking oracle green with 10 arena rows |
| 10 | S4 moderation, comments, inbox | **Done 2026-11-13** (`b969b26`): four probes 26/26, 27/27, 40/40, 39/39; `e2e.sh` 29 passed; gates 22 and 45 green (`CHECK inbox` exit 0, `CHECK authz` 10/10); `polaris-comments` and `polaris-authz` adopted |
| 11 | S5 stats, feeds, admin binaries | **Done 2026-11-14** (`3ac7f5e`) — corpus `0 shape(s) disagreed of 16 checked, 5 skipped`; `probe_s5_stats` 16/16; `probe_admin_binaries` **69/69** with four controls; three `concord-rs-*` timers declared in `scheduled.toml` (`active = false` until cutover); `CHECK feed-routes: 8 arm(s) passed, 0 failed`. **Dated correction 2026-11-14:** "feed parse" moves to row 12 — the feeds are page routes returning XML, not JSON routes, and `probe_s5_feeds` is that row's gate. Gates 4 and 5 are red for `media.polarisocial.xyz` and not for concord (recorded in the row-11 body below). |
so each slice's gate is "its rows of this list go green" and the remaining rows are visible while it
11 of 11 failed
0 of 11 failed
-> **26 passed, 0 failed**.
"`rank_*`, `milestones_e2e`, `feature_*` green", and those three suites are browser suites: their
E  seed statement failed: insert or update on table "arenas" violates foreign key constraint
scripts/parity/e2e.sh -> 29 passed, 0 failed
