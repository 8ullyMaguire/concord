# docs/plans/instance-statistics.md — plan card

Source: `docs/plans/instance-statistics.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

**Spec:** `docs/specs/instance-statistics-spec.md` (spec §4.13). **Plan written:** 2026-10-30.
**Milestones:** R13 (STAT-1), R14 (STAT-2), R15 (STAT-3) in `docs/PLAN-r4.md`.
| 2 | the split applies to `projects`/`tags`/`licenses`/`governance`/`members`/`documents` | **only `features` and `complaints` carry `origin`** (`0030_work_items.sql:21,25`). `projects` has no `origin` column and no migration adds one | those facets cannot produce a split. Spec §3.1 says "where the table carries `origin`", so they publish a plain count |
**SHIPPED 2026-11-06 (STAT-3.1–.3 only).** Migration `0032_instance_stats.sql`,
| 13 | STAT-3.4 (rising) and STAT-3.5 (leaderboard) are in this milestone | **STAT-3.5 shipped 2026-11-06**, once R12 gave it a metric to rank; **STAT-3.4 shipped 2026-11-06** on `0033_project_stats.sql`. This plan statement is why STAT-3.4 came last: "rank projects by the slope of … between two snapshots" cannot be derived from `instance_stats`, which records **one instance-wide row per day** and has no project column. Implementing it honestly needed exactly that table, which `0033` now provides: `project_stats(day, project_id, organic_features_shipped, organic_complaints_filed)`, cumulative and organic, written by `cmd/statsnapshot` in the same pass as the instance row. I bound the privacy question the plan never asked: a leaderboard names projects, so it also filters `visibility='public'` — every other statistics route publishes aggregates a private project contributes to invisibly. |
### STAT-3.1 Migration `0032_instance_stats.sql`
project column, so the slope had to come from `0033_project_stats.sql` —

## Copy-pasteable code / commands

// Census is the composition of the instance: what exists, not what happened.
type Census struct {
	// Tables that carry `origin` publish the split.
	FeatureStatus []ProvenanceCount `json:"features_by_status"`
	FeatureEffort []ProvenanceCount `json:"features_by_effort"`
	Complaints    []ProvenanceCount `json:"complaints_by_status"`

	// Tables that do not: a plain count, reused from search.go's FacetCount.
	Projects   []FacetCount `json:"projects_by_language"`
	Tags       []FacetCount `json:"projects_by_tag"`
	Licenses   []FacetCount `json:"projects_by_license"`
	Governance []FacetCount `json:"projects_by_governance"`
	Visibility []FacetCount `json:"projects_by_visibility"`
	Members    []FacetCount `json:"members_by_role"`
	Documents  []FacetCount `json:"documents_by_kind"`
	Arenas     []FacetCount `json:"arenas_by_type"`
}

// ProvenanceCount carries the split on the same struct, not as a second query: a caller that
// has to remember to fetch the split is a caller that will print a total without one.
//
// Three columns, because migration 0030 backfilled every pre-existing row to 'unknown':
// that population predates the backfill and is neither organic nor seeded.
type ProvenanceCount struct {
	Value   string `json:"value"`
	Total   int    `json:"total"`
	Organic int    `json:"organic"` // origin IN ('api','ui')
	Seeded  int    `json:"seeded"`  // origin IN ('seed','import')
	Unknown int    `json:"unknown"` // origin = 'unknown' (predates the 0030 backfill)
}

func (d *DB) Census(ctx context.Context) (Census, error)

GET /api/v1/stats/summary        # Census, public, no auth (reads are exempt from consent)

curl -s 127.0.0.1:8006/api/v1/stats/summary | python3 -c \
 'import sys,json; c=json.load(sys.stdin); print(c["features_by_status"][:2])'
# [{"value":"draft","total":981,"seed":981,"other":0}, ...]  <-- split present, sums to total

## Verification command and expected output

Standing rules: `make verify` green before every commit; no store method without a caller
(§27's export inventory gate); every route needs a reader in `assets/js`
(`reader_coverage_test.go`); no number in a document that the doc-number gate cannot verify.
Registered inside the existing `/api/v1` group. GET is not mutating, so the consent gate does
reader-coverage gate forbids a route with no reader, and no `/stats` page existed, so the page
**Verify:**
`make verify` green at 1167 tests. Verified live against a throwaway instance **and in a
**Verify:**
And the page-vs-API equality test (invariant 7): a Go test that fetches both and compares the
`make verify` green at 1174 tests.
| 13 | STAT-3.4 (rising) and STAT-3.5 (leaderboard) are in this milestone | **STAT-3.5 shipped 2026-11-06**, once R12 gave it a metric to rank; **STAT-3.4 shipped 2026-11-06** on `0033_project_stats.sql`. This plan statement is why STAT-3.4 came last: "rank projects by the slope of … between two snapshots" cannot be derived from `instance_stats`, which records **one instance-wide row per day** and has no project column. Implementing it honestly needed exactly that table, which `0033` now provides: `project_stats(day, project_id, organic_features_shipped, organic_complaints_filed)`, cumulative and organic, written by `cmd/statsnapshot` in the same pass as the instance row. I bound the privacy question the plan never asked: a leaderboard names projects, so it also filters `visibility='public'` — every other statistics route publishes aggregates a private project contributes to invisibly. |
Same shape as `cmd/healthsync`: one pass, `-dry-run`, `-day YYYY-MM-DD` (default today UTC),
exit non-zero on failure. `INSERT … ON CONFLICT(day) DO UPDATE` so a second run on the same
a point at the same x. `cmd/statsnapshot` writes the day's project rows in the same pass as the
**Verify:**
  seeds one that way — the mutant that drops the clause survives every other test).
**Verify:**
1. **STAT-1 + STAT-2 in one commit** (the reader-coverage gate forbids a route without a page,
   and the latency numbers are what the page is for). `make verify`, then the two curls above,
2. **STAT-3.** `make verify`, the double-run snapshot check, and `GET /stats/history` returning

## RED/GREEN evidence

Standing rules: `make verify` green before every commit; no store method without a caller
`make verify` green at 1167 tests. Verified live against a throwaway instance **and in a
`make verify` green at 1174 tests.
  seeds one that way — the mutant that drops the clause survives every other test).
