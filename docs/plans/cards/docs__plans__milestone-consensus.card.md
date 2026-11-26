# docs/plans/milestone-consensus.md — plan card

Source: `docs/plans/milestone-consensus.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Implements `docs/specs/milestone-consensus-spec.md`. Written for an implementer with no context
**Read first:** `§46` of `docs/REMAINING.md`. This surface exists because a status without a
- Adding tests moves the test count, and `scripts/check_doc_numbers.py` fails on any prose that
  states it: `python3 scripts/check_doc_numbers.py` names every stale `file:line`.
## M1 — Migration `0040_milestone_arena.sql` (5 min)
`internal/db/migrations/0040_milestone_arena.sql`:
2. `python3 scripts/check_doc_numbers.py` — fix every stale count it names (the test count moves).
3. `docs/REMAINING.md` §47 — the as-built record, written AFTER the walk, with the curl output.
4. `docs/PLAN-r4.md` — the R17 row loses "except a milestone-level consensus call"; the

## Copy-pasteable code / commands

-- V6: a milestone is a thing a project can DECIDE, not only a label it can apply.
--
-- Two CHECK constraints widen here -- arenas.type and arena_entries.entity_type -- and
-- SQLite cannot alter either, so both tables are rebuilt. The copies are column-for-column
-- and were taken from `.schema` on the deployed instance, not from migration 0017 (which
-- 0018 had already rebuilt once).

PRAGMA foreign_keys = OFF;

CREATE TABLE arenas_new (
    id         INTEGER PRIMARY KEY,
    type       TEXT NOT NULL CHECK (type IN
                ('feature-priority','solution','list','request','alternatives','use-case',
                 'milestone')),
    project_id INTEGER REFERENCES projects(id) ON DELETE CASCADE,
    feature_id INTEGER REFERENCES features(id) ON DELETE CASCADE,
    question   TEXT NOT NULL DEFAULT '',
    use_case   TEXT,
    created_at REAL NOT NULL
);
INSERT INTO arenas_new (id, type, project_id, feature_id, question, use_case, created_at)
    SELECT id, type, project_id, feature_id, question, use_case, created_at FROM arenas;
DROP TABLE arenas;
ALTER TABLE arenas_new RENAME TO arenas;

CREATE UNIQUE INDEX idx_arenas_feature_priority
    ON arenas(project_id) WHERE type = 'feature-priority';
CREATE UNIQUE INDEX idx_arenas_solution
    ON arenas(feature_id) WHERE type = 'solution';
CREATE UNIQUE INDEX idx_arenas_use_case
    ON arenas(project_id, use_case) WHERE type = 'use-case' AND use_case IS NOT NULL;
CREATE UNIQUE INDEX idx_arenas_alternatives
    ON arenas(project_id, use_case) WHERE type = 'alternatives' AND use_case IS NOT NULL;
-- ONE milestone arena per project: milestones compete with each other and with doing
-- nothing, which is the whole reason to rank them (spec 4.1).
CREATE UNIQUE INDEX idx_arenas_milestone
    ON arenas(project_id) WHERE type = 'milestone';

CREATE TABLE arena_entries_new (
    arena_id        INTEGER NOT NULL REFERENCES arenas(id) ON DELETE CASCADE,
    entity_type     TEXT NOT NULL CHECK (entity_type IN
                     ('feature','solution','project','list_entry','milestone')),
    entity_id       INTEGER NOT NULL,
    r               REAL NOT NULL DEFAULT 1500,
    rd              REAL NOT NULL DEFAULT 350,
    sigma           REAL NOT NULL DEFAULT 0.06,
    games           INTEGER NOT NULL DEFAULT 0,
    is_baseline     INTEGER NOT NULL DEFAULT 0,
    parent_entry_id INTEGER,
    updated_at      REAL NOT NULL,
    PRIMARY KEY (arena_id, entity_type, entity_id)
);
INSERT INTO arena_entries_new (arena_id, entity_type, entity_id, r, rd, sigma, games,
                               is_baseline, parent_entry_id, updated_at)
    SELECT arena_id, entity_type, entity_id, r, rd, sigma, games,
           is_baseline, parent_entry_id, updated_at FROM arena_entries;
DROP TABLE arena_entries;
ALTER TABLE arena_entries_new RENAME TO arena_entries;

CREATE INDEX idx_arena_entries_entity ON arena_entries(entity_type, entity_id);

cd ~/code/projects/concord && go test ./internal/db/ -count=1
sqlite3 /tmp/m40.db < /dev/null   # (scratch DB is created by the test run)

// ArenaMilestone ranks a project's milestones against each other and against doing
// nothing (§4.3's baseline). One per project, like feature-priority, because a rating
// with no competitor answers no question.
ArenaMilestone = "milestone"

// EntityMilestone is the entry type inside it.
EntityMilestone = "milestone"

## Verification command and expected output

- `make verify` (static) and `make gates` (mutation) run **serially**, never in one shell —
- Adding tests moves the test count, and `scripts/check_doc_numbers.py` fails on any prose that
**Verify:**
cd ~/code/projects/concord && go test ./internal/db/ -count=1
sqlite3 /tmp/m40.db < /dev/null   # (scratch DB is created by the test run)
Expected: `ok  git.polarisocial.xyz/concord/concord/internal/db` and, on a migrated DB,
**Verify:** `go build ./... && go vet ./internal/store/` → no output.
**Verify:** `go test ./internal/store/ -run 'Milestone' -count=1` → `ok`.
**Verify:** `go test ./internal/store/ -run 'MilestoneCall' -count=1` → `ok`, with tests
HTTP body, in M7, and assert it there. Write the assertion now as a store test that calls the
**Verify:**
go test ./internal/store/ -run 'Milestone' -count=1
Expected: `ok`, with these tests green:
`milestoneInProject` = the existing pattern: `requireProjectID` + parse `{id}` + verify the
**Verify** (against a scratch instance, never the deployed one):
go test ./internal/httpapi/ -run 'MilestoneConsensus' -count=1
Expected tests: `TestOpeningAMilestoneCallAnswers201Then409`, `TestTheReadinessRouteNamesTheFailingCondition`,
`reader_coverage_test.go` needs a row for each new route in the same commit — `make verify`
**Verify:** `make verify` → `all checks passed`; then the browser walk in M9.
2. `python3 scripts/check_doc_numbers.py` — fix every stale count it names (the test count moves).

## RED/GREEN evidence

// The question is fixed rather than passed in: a milestone arena always answers the same
// failed (§4.3). Reported condition by condition for the same reason SolutionCallReadiness
	// An already-open call is reported, not counted as a failed condition: the milestone is
Expected: `ok`, with these tests green:
**Verify:** `make verify` → `all checks passed`; then the browser walk in M9.
Done when: `make verify`, `make gates`, `make e2e` all green on one commit, the live transcript
