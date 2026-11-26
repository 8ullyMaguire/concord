# docs/plans/moderation.md — plan card

Source: `docs/plans/moderation.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

**Date:** 2026-11-11 · **Spec:** `docs/specs/moderation-spec.md` · **Branch:** `master`
curation queue, `docs/REMAINING.md` §36–§37; M3 2026-11-12, §40). M4 is still plan and still gated
- if a gate fails, the doc numbers move in the same commit (`scripts/check_doc_numbers.py`
**File:** `internal/db/migrations/0034_moderation.sql` (new; 0033 is the newest)
sqlite3 /tmp/mig.db < internal/db/migrations/0001_init.sql 2>/dev/null || true
- `PRIMARY KEY (arena_id, entity_type, entity_id)` — `migrations/0017_arenas.sql:139`, so
   `tests/e2e/audit_e2e.py` (the select narrows the rendered rows), and a new
   `tests/e2e/rank_links_e2e.py` (the two links, with and without the `concord_nav` cookie),
`docs/plans/curation-queue.md` (the plan) and `docs/REMAINING.md` §36 (what it cost and what it

## Copy-pasteable code / commands

-- An act that reverses another. Nullable, because most acts reverse nothing, and the
-- self-reference keeps "undone by" in the log instead of in a second table that could
-- disagree with it.
ALTER TABLE audit_log ADD COLUMN undoes INTEGER REFERENCES audit_log(id);

-- Keyset paging. The existing index is (project_id, created_at); a cursor compares
-- (created_at, id), and without the id in the index two acts in the same millisecond can
-- repeat or skip a row across pages.
CREATE INDEX idx_audit_keyset ON audit_log(project_id, created_at DESC, id DESC);

cd /home/alvaro/mnt/thinkcentre/personal/documents/code/projects/concord
cp /tmp/t.db /tmp/mig.db 2>/dev/null; rm -f /tmp/mig.db
sqlite3 /tmp/mig.db < internal/db/migrations/0001_init.sql 2>/dev/null || true
sqlite3 /tmp/mig.db 'ALTER TABLE audit_log ADD COLUMN undoes INTEGER REFERENCES audit_log(id); CREATE INDEX idx_audit_keyset ON audit_log(project_id, created_at DESC, id DESC); PRAGMA index_list(audit_log);'

go test ./internal/db/ -run TestMigrate -count=1

## Verification command and expected output

Milestones run in order; each ends with a gate that must be *observed*, not assumed. The Go
here (`gofmt -l` clean, `go vet` clean, `go test` ok, 4 test functions), so its symbols are
- `make verify`, not `go test ./...`, before every milestone commit;
- if a gate fails, the doc numbers move in the same commit (`scripts/check_doc_numbers.py`
**Verify** (SQLite refuses a second ALTER in some old versions, so apply to a copy first):
Expected: `idx_audit_keyset` listed. Then let the real migrator do it:
go test ./internal/db/ -run TestMigrate -count=1
Expected: `ok  \tconcord/internal/db`.
**Verify:**
gofmt -l internal/ledger && go vet ./internal/ledger/ && go test ./internal/ledger/ -count=1 -v
Expected (4 tests, all PASS, and no file listed by `gofmt -l`):
--- PASS: TestValidate (0.00s)
--- PASS: TestProject (0.00s)
--- PASS: TestCursorRoundTripsAndOrdersStrictly (0.00s)
--- PASS: TestDecodeRefusesRatherThanStartingAtPageOne (0.00s)
// holding a role in it. It is separate from TrustLevelMin (the gate on direct feature-status
**Verify:** `go test ./internal/config/ -count=1` → `ok`.
**Verify (the store tests are §2 step 7):**
**Verify:**
Expected: build silent, `2`.

## RED/GREEN evidence

Appendix A and Appendix B, which are compiled and green.
Verified: `go test ./...` green on thinkcentre (httpapi 284s, store 170s, 1228 tests), vet,
   routes, and `make a11y-check` stays green (the panel is a `<section>` with a heading and
