# docs/specs/contribution-feed-spec.md — plan card

Source: `docs/specs/contribution-feed-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

**Plan:** `docs/plans/contribution-feed.md` (four tickets, CF-1 … CF-4).

## Copy-pasteable code / commands

-- CF-1
ALTER TABLE projects ADD COLUMN repo_url  TEXT;
ALTER TABLE projects ADD COLUMN repo_host TEXT;      -- 'forgejo' | 'github' | 'codeberg'
ALTER TABLE project_metrics ADD COLUMN newcomer_response_hours REAL;
ALTER TABLE project_metrics ADD COLUMN newcomer_sample         INTEGER NOT NULL DEFAULT 0;

CREATE TABLE forge_events (
    id           INTEGER PRIMARY KEY,
    repo_full    TEXT NOT NULL,          -- 'owner/name', as the forge spells it
    kind         TEXT NOT NULL           -- push | pr_opened | pr_closed | pr_review | pr_comment
                 CHECK (kind IN ('push','pr_opened','pr_closed','pr_review','pr_comment')),
    number       INTEGER,                -- PR number; NULL for push
    actor        TEXT NOT NULL DEFAULT '',
    at           REAL NOT NULL,
    received_at  REAL NOT NULL,
    UNIQUE (repo_full, kind, number, actor, at)   -- redelivery is idempotent
);
CREATE INDEX forge_events_repo ON forge_events (repo_full, at);

-- CF-2
ALTER TABLE features ADD COLUMN difficulty          TEXT;   -- S | M | L, NULL = unlabelled
ALTER TABLE features ADD COLUMN time_budget_minutes INTEGER;
ALTER TABLE features ADD COLUMN needs_mentor        INTEGER NOT NULL DEFAULT 0;
ALTER TABLE features ADD COLUMN origin              TEXT NOT NULL DEFAULT 'api'
    CHECK (origin IN ('api','seed','import','ui'));
ALTER TABLE complaints ADD COLUMN origin            TEXT NOT NULL DEFAULT 'api'
    CHECK (origin IN ('api','seed','import','ui'));

CREATE TABLE work_item_claims (
    feature_id  INTEGER NOT NULL REFERENCES features(id) ON DELETE CASCADE,
    user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    claimed_at  REAL NOT NULL,
    released_at REAL,
    PRIMARY KEY (feature_id, user_id)
);
CREATE UNIQUE INDEX work_item_claims_active
    ON work_item_claims (feature_id) WHERE released_at IS NULL;

GET  /api/v1/projects/{slug}/work-items            # the project's open work, labelled
PUT  /api/v1/features/{id}/work-item               # difficulty, time_budget_minutes, needs_mentor
POST /api/v1/features/{id}/claim                   # {minutes}; 409 if an active claim exists
DELETE /api/v1/features/{id}/claim                 # release (released_at, never a delete)
GET  /api/v1/contribute/next?minutes=60&language=go&tag=cli
GET  /api/v1/contribute/answers                     # the Finder question catalog, as for /finder

## Verification command and expected output

tree (`S` = one file, a test exists, a documented command reproduces it). A feature can be
3. Report a per-project line and exit non-zero if any project failed, so cron notices.
   label bug, not a crash — which is exactly why it needs a test rather than a try.
## 9. Invariants to test
   COALESCE bug, pinned by a test that fails on today's code).

## RED/GREEN evidence

3. Report a per-project line and exit non-zero if any project failed, so cron notices.
   mutant-tested and a second implementation would not be.
6. A failed fetch leaves the previous `health_score` untouched (unknown ≠ zero).
