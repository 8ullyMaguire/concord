# docs/plans/idea-intake-and-milestones.md — plan card

Source: `docs/plans/idea-intake-and-milestones.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

`docs/specs/idea-intake-and-milestones-spec.md`; read §1 (the measurement), §3 (M1) and §4 (M2)
1. **Migrations are append-only.** Add `0036_*.sql` and `0037_*.sql`; never edit `0001_init.sql`.
   The tree's last migration is `0035_curation_reviews.sql`, so `0036` is next.
6. **Adding tests moves the test count** and `docs/HANDOFF.md` states it — grep the docs for the old
### S1. Migration `0036_intake_modes.sql`
`internal/db/migrations/0036_intake_modes.sql`:
-- Intake modes (spec docs/specs/idea-intake-and-milestones-spec.md §3).
  `docs/REMAINING.md`.
### S6. Migration `0037_milestones.sql`
(`sqlite3 live.db < 0037_milestones.sql`), `select count(*) from features where milestone_id is
**Verify:** `pytest tests/e2e/board_milestone_e2e.py -q` (new): a board filtered to one milestone
filed at V3 and rejected in `docs/IDEAS.md`.

## Copy-pasteable code / commands

-- Intake modes (spec docs/specs/idea-intake-and-milestones-spec.md §3).
--
-- The default is the behaviour that already exists, so this migration changes no
-- project's semantics: every project on the instance is complaint_first, and the
-- 332 features on project `concord` all carry a complaint. The column exists so a
-- project can say otherwise, not so it can drift silently.
ALTER TABLE projects ADD COLUMN intake_mode TEXT NOT NULL DEFAULT 'complaint_first'
    CHECK (intake_mode IN ('complaint_first','idea_first','both'));

go test ./internal/db/ -run TestMigrations -count=1     # schema applies to :memory:

	// IntakeMode decides whether a feature must trace to a complaint (spec
	// §3.1): complaint_first (the default and the product's premise),
	// idea_first (ideas may be filed before anyone is hurt) or both.
	IntakeMode string `json:"intake_mode"`

## Verification command and expected output

4. **`make verify` then `make gates`, serially, never in one shell.** `gates` rewrites
   `internal/httpapi/finder.go` in place and a concurrent `verify` produces a failure that reproduces
5. **Run `make verify` on the untouched tree first.** Without that baseline a red gate after your
6. **Adding tests moves the test count** and `docs/HANDOFF.md` states it — grep the docs for the old
**Verify:**
go test ./internal/db/ -run TestMigrations -count=1     # schema applies to :memory:
Expected: `ok  git.polarisocial.xyz/concord/concord/internal/db`.
**Verify:**
go test ./internal/store/ -run TestGetProject -count=1
Expected in five minutes of work: the test passes, and after a deploy the live JSON carries
**Verify** — a store test that fails on the unfixed code:
	// with or without a linked complaint, and assert the error.
go test ./internal/store/ -run TestIntakeModeDecides -count=1 -v
Expected: PASS. **Then mutate it:** change `mode == IntakeComplaintFirst` to `mode !=
IntakeComplaintFirst` and re-run — the `complaint_first`/`complaint` case must fail. A test that
passes with the branch inverted is not a test.
### S4. The `ready` gate
**Verify:** `go test ./internal/store/ -run TestReadyRequiresEvidence -count=1` — three cases
**Verify:** `make verify` green; then a browser check that an `idea_first` project's form has no
**Verify:** `go test ./internal/db/ -count=1`; then on a copy of the live DB

## RED/GREEN evidence

5. **Run `make verify` on the untouched tree first.** Without that baseline a red gate after your
**Verify:** `make verify` green; then a browser check that an `idea_first` project's form has no
