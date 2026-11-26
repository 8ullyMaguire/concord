# docs/specs/idea-intake-and-milestones-spec.md — plan card

Source: `docs/specs/idea-intake-and-milestones-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

(`seed/concord_ideas.json`, 38 rows, `docs/IDEAS.md`, `docs/REMAINING.md` §42); M1 and M2 have an
implementable plan in `docs/plans/idea-intake-and-milestones.md`. M3 and M4 are specified here and
**Supersedes:** nothing. Extends `docs/concord-spec-r4.md` §6.2 (a feature traces to a validated
| tables whose name contains `milestone` | 0 | `grep -c milestone internal/db/migrations/0001_init.sql` (comments only) |
  `docs/REMAINING.md` uses for a defect it chose not to fix.
The shipped copy (`docs/IDEAS.md`, part 1) says an unlinked feature "ranks on nothing". **No code
- **No roadmap parser.** `docs/PLAN-r4.md` describes the plan; the instance owns it. A doc parser makes
`scripts/file_ideas.py --only intake_modes,milestones,roadmap_view,scheduling` files the four theme
`docs/REMAINING.md` §43.2.

## Copy-pasteable code / commands

CREATE TABLE milestones (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    body        TEXT NOT NULL DEFAULT '',
    target_date REAL,                      -- nullable: a date nobody agreed to is worse than none
    status      TEXT NOT NULL DEFAULT 'planned'
                CHECK (status IN ('planned','active','done','cancelled')),
    created_at  REAL NOT NULL,
    UNIQUE (project_id, title)
);
ALTER TABLE features ADD COLUMN milestone_id INTEGER REFERENCES milestones(id) ON DELETE SET NULL;
CREATE INDEX features_milestone ON features(milestone_id);

## Verification command and expected output

decision into a test rather than into a release note.
## 7. Invariants, each with the test that holds it
1. `complaint_first` + no complaint → `ErrInvalid`, and the message names the mode — store test
   test over the three modes, because a mode that behaves like its neighbour is a mode nobody set.
   test asserts the rating is untouched by provenance (this is the V8 decision, made executable).
**11.1 The ready gate has no mode exemption.** §3.1 frees the FILING in an

## RED/GREEN evidence

  ones that failed this hard are named in §9 instead.
