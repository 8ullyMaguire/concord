# docs/specs/moderation-spec.md — plan card

Source: `docs/specs/moderation-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

deployed as the curation queue**, `docs/plans/curation-queue.md`: one filterable list over every
rows in `docs/REMAINING.md` §36, not omissions.
**Supersedes:** nothing. Extends `docs/specs/audit-log.md` (the viewer) into a moderation surface.
| `audit_log` table | `internal/db/migrations/0001_init.sql:338` — `(id, project_id, actor_id, action, entity, entity_id, detail, created_at)`, index on `(project_id, created_at)` | live, 20+ writers |
| arena entry schema | `migrations/0017_arenas.sql:103` — `(arena_id, entity_type, entity_id, r, rd, sigma, games, updated_at)` | live |
| the estate's working modlog | darkhold `crates/app/src/routes/governance.rs:966-1030`, store `crates/db/src/governance.rs:1833` — `/modlog`, keyset cursor on `(created_at, id)`, actor published as pseudonym, panel decisions anonymised | live |
| stash-box's own log | `~/code-local/go/stash-box` — `grep -rn "modif" --include=*.graphql --include=*.go --include=*.sql` returns criterion *modifiers* and edit field-state only: **no mod log**. Its moderation record is per-entity edit history carried in `edit` rows | measured 2026-11-11 |
One migration, `0034_moderation.sql`, additive only:

## Copy-pasteable code / commands

-- An act that reverses another. Nullable because most acts reverse nothing, and a
-- self-reference keeps the relationship in the log rather than in a second table.
ALTER TABLE audit_log ADD COLUMN undoes INTEGER REFERENCES audit_log(id);

-- Keyset paging. The existing index leads with project_id and created_at, so the
-- cursor's second key (id) is not ordered by it; without this, two acts in the same
-- millisecond can repeat or skip a row across pages.
CREATE INDEX idx_audit_keyset ON audit_log(project_id, created_at DESC, id DESC);

{"reason":"spam: repeated link drops","prev":{"status":"draft","elo_r":1500,"elo_rd":350,"elo_vol":0.06,"games":3},"arena_id":7}
{"reason":"the removal was mistaken","undoes":1234}

POST   /api/v1/projects/{slug}/moderation/arena/remove
       body {"feature_id": 123, "arena_id": 7, "reason": "…", "confirm": true}
       -> 201 {"act": {…projected row…}, "undo": {"action":"arena.restore","target":1234}}

POST   /api/v1/projects/{slug}/moderation/arena/restore
       body {"feature_id": 123, "arena_id": 7, "reason": "…", "undoes": 1234}
       -> 200 {"act": {…}}

POST   /api/v1/projects/{slug}/moderation/undo
       body {"audit_id": 1234, "reason": "…"}
       -> 200 {"act": {…}}          # dispatches to the right restore

GET    /api/v1/projects/{slug}/audit            (existing, gains parameters)
       ?action=arena.remove&actor=<id>&entity=feature&since=<unix>&until=<unix>
       &q=<text>&cursor=<opaque>&limit=<1..200>
       -> {"entries":[…], "total":N, "limit":N, "next_cursor": "…|…"|null}

## Verification command and expected output

mirror is generated from the same test-vector file the crate's own tests use, so the two
| `feature.reject`, `feature.unreject` | role ≥ `maintainer` (unchanged: `PUT …/features/{id}/status` already exists and its gate is not moved) | §6.8 puts phase transitions there |
**87 at `trust_level` 0 and exactly one at 1**, and `trust_config.max_level = 1`. A gate
is real but has never been used as a gate anywhere in the tree, and picking a threshold
`polaris-ledger-go` — the rules, projection, validation and cursor with the crate's test
Each is a command, not an adjective; the plan carries the exact expected output.
   when a new act is inserted between pages (the cursor test, not an offset test).
7. `make verify` green; the two new acts appear in `reader_coverage_test.go`'s inventory.
supplies what the crate supplies, with the crate's test vectors as the contract between
them — one JSON file, two test suites, and a mismatch is a red test in whichever language
5. `make verify` green.

## RED/GREEN evidence

7. `make verify` green; the two new acts appear in `reader_coverage_test.go`'s inventory.
them — one JSON file, two test suites, and a mismatch is a red test in whichever language
5. `make verify` green.
