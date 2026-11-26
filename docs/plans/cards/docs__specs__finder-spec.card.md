# docs/specs/finder-spec.md — plan card

Source: `docs/specs/finder-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

**Status:** approved for build. Extends `docs/concord-spec-r4.md` §4.5 (Scout) and
| GraphQL (§10.3) | no GraphQL exists; `docs/PLAN-r4.md` "Non-goals" already excludes it |
Three tables (`0021_capabilities.sql`):
`0022_field_reports.sql`:
7. `docs/HANDOFF.md` and `docs/PLAN-r4.md` updated: R5 shipped, R8 added.

## Copy-pasteable code / commands

capabilities(
  key         TEXT PRIMARY KEY,       -- 'wip-limits', normalised
  label       TEXT NOT NULL,          -- "WIP limits"
  category    TEXT NOT NULL,          -- 'project-management'
  kind        TEXT NOT NULL CHECK (kind IN ('boolean','enum')),
  values      TEXT NOT NULL,          -- JSON array; 'yes','partial','no' for boolean
  -- The three-way distinction the Finder engine depends on: `no` and
  -- `unknown` must be different strings or the engine cannot honour
  -- principle §2.7 ("unknown is not no").
  created_at  REAL NOT NULL
)

capability_assertions(
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  capability    TEXT NOT NULL REFERENCES capabilities(key),
  project_id    INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  value         TEXT NOT NULL CHECK (value IN ('yes','partial','no','unknown')),
  evidence      TEXT NOT NULL DEFAULT '',
  asserted_by   INTEGER NOT NULL REFERENCES users(id),
  asserted_at   REAL NOT NULL,
  UNIQUE(capability, project_id)      -- one current assertion per (cap, project)
)

capability_confirmations(
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  assertion_id INTEGER NOT NULL REFERENCES capability_assertions(id) ON DELETE CASCADE,
  user_id      INTEGER NOT NULL REFERENCES users(id),
  confirmed    INTEGER NOT NULL CHECK (confirmed IN (0,1)),
  at           REAL NOT NULL,
  UNIQUE(assertion_id, user_id)       -- one vote per person per assertion
)

field_reports(
  id           INTEGER PRIMARY KEY AUTOINCREMENT,
  project_id   INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  user_id      INTEGER NOT NULL REFERENCES users(id),
  version      TEXT NOT NULL DEFAULT '',
  use_case     TEXT NOT NULL DEFAULT '',   -- tagged; §4.7 "use case (tagged)"
  environment  TEXT NOT NULL DEFAULT '',   -- 'arm64','docker','bare metal'
  scale        TEXT NOT NULL DEFAULT '',
  duration     TEXT NOT NULL DEFAULT '',
  outcome      TEXT NOT NULL CHECK (outcome IN
                 ('worked','worked-with-caveats','abandoned','migrated-away')),
  migrated_to  TEXT NOT NULL DEFAULT '',
  caveats      TEXT NOT NULL DEFAULT '',
  workaround   TEXT NOT NULL DEFAULT '',
  advice       TEXT NOT NULL DEFAULT '',
  removed      INTEGER NOT NULL DEFAULT 0,
  removed_by   INTEGER REFERENCES users(id),
  removal_reason TEXT NOT NULL DEFAULT '',
  created_at   REAL NOT NULL
)

field_report_responses(
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  report_id   INTEGER NOT NULL REFERENCES field_reports(id) ON DELETE CASCADE,
  user_id     INTEGER NOT NULL REFERENCES users(id),
  body        TEXT NOT NULL,
  is_owner    INTEGER NOT NULL DEFAULT 0,
  created_at  REAL NOT NULL
)

fit = capability_match      (0..1, unknown contributes 0 but incurs the penalty)
    + platform_match        (0..1)
    + governance_match      (0..1, small weight: it is a real but weak signal)
    + field_report_rate     (0..1, weighted by §4.2)
    + arena_standing        (0..1, 0 when there are no entries — see below)
    - unknown_data_penalty  (0.05 per unknown field)

## Verification command and expected output

3. **Finder engine** — dynamic question selection by expected information gain,
**Selection: highest expected information gain**, computed from the *observed*
change — and a test asserts it is *computed*, so the day it silently becomes a
1. `make verify` green.
3. Every §3.3 and §4.3 AC has a named test that fails when its rule is broken.
that the test suite as it stood could not. They are recorded here because each

## RED/GREEN evidence

1. `make verify` green.
