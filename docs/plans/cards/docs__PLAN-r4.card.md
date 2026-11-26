# docs/PLAN-r4.md — plan card

Source: `docs/PLAN-r4.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

**Historical from 2026-11-14: the milestone table below tracks the Go implementation. The live state list is `docs/plans/post-port-roadmap.md`.**
Derived from `docs/concord-spec-r4.md` (recovered 2026-10-02 from the session
transcript; it had never been written to disk). M0–M12 in `docs/PLAN.md` are
- `docs/PLAN.md`: mark r4 milestones, correct the Current State block.
- `docs/ARCHITECTURE.md`: the arena abstraction and why.
already exist and already lie. Full detail: `docs/plans/contribution-feed.md` CF-1.
- Migration `0031_repo_identity.sql`: `projects.repo_url`, `projects.repo_host`,
- Migration `0030_work_items.sql` (R10 was built first, so it took the number R9 was
- Migration `0032_instance_stats.sql`: one row per day, `day TEXT PRIMARY KEY`.
  (rising) on `0033_project_stats.sql`, which the sentence above did not anticipate — a
**These numbers are gated.** `scripts/check_doc_numbers.py` fails when a document
| r4 spec recovered to `docs/concord-spec-r4.md` | done | 55,987 chars, was only ever in the transcript |

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

| Ranking->consensus gating | **shipped** | gate + agenda live; the ADR on close writes a `decision record` |
| Field reports | **shipped** (2026-10-03) | §4.7. Store + 16-mutant gate + `GET /api/v1/projects/{id}/field-reports` + project-page panel. §4.7's per-environment split is rendered |
| Project-page solutions panel | **shipped** | §4.10. `solutionsPanel()` in project.js, with a script-level test |
means there is code, a migration and a test -- not that the surface is complete.
states a schema version, migration count, table count or test count that
| R4 ranking->consensus gating | **shipped** | `0019_solution_consensus_calls.sql`; agenda, eligibility gate, and the ADR on close (a `kind='adr'` document). The ADR now carries **the ranking the decision was made against** (`docs/REMAINING.md` §21.2) — §6.5's "the ranking is the fallback chain", so the runner-up is marked as the pre-agreed fallback, and "why this and not the runner-up" is answerable from the record |
| **R15 snapshot history + derived surfaces** | **STAT-3.1–.5 shipped 2026-11-06** | Migration `0032_instance_stats.sql` (one row per day, `PRIMARY KEY(day)` so a second run **corrects** rather than appends), `internal/store/statsnapshot.go` (`ComputeSnapshot`/`WriteSnapshot`/`SnapshotHistory`), `cmd/statsnapshot`, `GET /api/v1/stats/history?days=90` (a bare array, capped at 365), and `deploy/concord-statsnapshot.{service,timer}` (daily 03:10 UTC, `Persistent=true`). Two consecutive runs leave exactly one row, verified live. **STAT-3.5 (responsiveness leaderboard) shipped 2026-11-06**: `ResponsivenessLeaderboard` + `GET /api/v1/stats/responsiveness` (a bare array, fastest first, `newcomer_sample >= 5`, a slug tiebreak so the order is stable) and a card on `/stats`. It publishes NAMED projects, so it also filters `visibility='public'` — unlike every other statistics route, which publishes aggregates a private project contributes to invisibly. **STAT-3.4 (rising) shipped 2026-11-06**: the plan sentence was unimplementable as written — `instance_stats` records one instance-wide row per day and has no project column, so a project slope was not derivable from it at all. Migration `0033_project_stats.sql` adds `project_stats(day, project_id, organic_features_shipped, organic_complaints_filed)`, `PRIMARY KEY(day, project_id)` so a second run corrects rather than appends, counts CUMULATIVE and ORGANIC (a stored delta is wrong the moment a run is missed; seed/import rows would make the slope a chart of an import script). `cmd/statsnapshot` writes that day's rows in the same pass as the instance row. `GET /api/v1/stats/rising` ranks by organic features per week across **each project's own** first-and-last span, requires `julianday(last) - julianday(first) >= 14` (`RisingMinDays`) or the project is ABSENT, carries the span in every row, keeps signed deltas rather than clamping them, filters `visibility='public'` (it names projects), and shows health as a LEVEL beside the slope from `ProjectHealth` — never the `project_metrics.health_score` column, which is 0 for every project. Card on `/stats` with a stated empty state. Three plan statements were wrong; the sharpest is that `sql.NullFloat64` has no `MarshalJSON`, so the API published `{"Float64":0,"Valid":false}` where the spec wants `null` |
signatures, routes, the test per rule, the mutation arms, the live walk). It is the next thing to
The two gaps the 2026-11-11 measurement pass put in front of those, still open and still the owner's
   gate and the only path that opens one — or the statuses are wrong. A board claiming 87
Unchanged from the last pass: 2,325 complaints are `validated` and **none** is `open`, so
measurement pass, and R9/R13 are the two that must land before any page claims a number.
**Updated 2026-10-16 (ninth pass).** Both candidates named here on 2026-10-15 are now
done, and each was done somewhere other than where this section expected:
**Where a next pass should look** — the pattern that has paid four times now, rather than a
unreliable as a test that never met its mutant.
log could be written by twenty call sites and read by none until this pass.

## RED/GREEN evidence

| Field reports | **shipped** (2026-10-03) | §4.7. Store + 16-mutant gate + `GET /api/v1/projects/{id}/field-reports` + project-page panel. §4.7's per-environment split is rendered |
- A failed fetch leaves the previous row: unknown health is not zero health, or a
   `concord-healthsync` logs `synced 5, skipped 0, failed 1 of 6` and exits 1 every hour,
   before seeding. The one failed fetch is `ferrisfeed`, whose `repo_url`
unreliable as a test that never met its mutant.
