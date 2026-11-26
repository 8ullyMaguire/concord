# docs/plans/audit-log.md — plan card

Source: `docs/plans/audit-log.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Implements `docs/specs/audit-log-spec.md`. Written 2026-10-05, before any code.
	// MaxOpenConns(1) (docs/PLAN.md rule 6): the COUNT cannot run while the rows
**Files:** `tests/e2e/audit_e2e.py` **(new)**, `pytest.ini` `python_files` (edit),
python3 -m pytest tests/e2e/audit_e2e.py -q     # expect 4 passed
   pytest's patterns, so a bare `pytest tests/e2e` collected 35 of 149 tests and
python3 -m pytest tests/e2e --collect-only   149 tests collected (was 35)
tests/e2e/audit_ui_mutants.py         7/7 killed, 0 survived, source restored byte-identical

## Copy-pasteable code / commands

make verify    # green: vet + 718 top-level tests + 148 subtests, exit 0, 10 packages
go 1.27.1
live: 127.0.0.1:8006, v0.4.0-voting-56-g3ffae12, schema 22, 78 tables

// AuditFilter is what the viewer narrows on. Every field is optional; the zero
// value matches the whole log.
//
// Text is a LIKE and not an FTS5 MATCH on purpose (spec §3): `detail` is
// free text written by 20+ call sites with no shared vocabulary, so an FTS5
// tokeniser would silently drop most of what a user types.
type AuditFilter struct {
	ProjectID  int64
	Action     string
	ActorID    int64
	EntityType string
	EntityID   int64
	Text       string
	Since      float64
	Offset     int
	Limit      int
}

// AuditPage is one page plus the total the page is drawn from.
//
// Total is not decoration: a client that renders "50 of ?" is guessing, and a
// client that pages to an empty page has no way to tell "past the end" from
// "nothing matches".
type AuditPage struct {
	Entries []AuditLogEntry `json:"entries"`
	Total   int             `json:"total"`
	Offset  int             `json:"offset"`
	Limit   int             `json:"limit"`
}

// AuditEntry is AuditLogEntry plus the resolved actor display name.
//
// Display name only, never username or email, for the reason admin_ledger is
// public: an audit row is meant to be read. The email rule is spec §5.1's and is
// enforced by a test that asserts the string is absent from the whole body.
type AuditEntry struct {
	AuditLogEntry
	ActorDisplayName *string `json:"actor_display_name"`
}

func (d *DB) ListAudit(ctx context.Context, f AuditFilter) (AuditPage, error) {
	if f.Limit <= 0 || f.Limit > 200 {
		f.Limit = 50
	}
	if f.Offset < 0 {
		f.Offset = 0
	}

	where := []string{"project_id = ?"}
	args := []any{f.ProjectID}
	if f.Action != "" {
		where = append(where, "action = ?")
		args = append(args, f.Action)
	}
	if f.ActorID != 0 {
		where = append(where, "actor_id = ?")
		args = append(args, f.ActorID)
	}
	if f.EntityType != "" {
		where = append(where, "entity = ?")
		args = append(args, f.EntityType)
	}
	if f.EntityID != 0 {
		where = append(where, "entity_id = ?")
		args = append(args, f.EntityID)
	}
	if f.Since > 0 {
		where = append(where, "created_at >= ?")
		args = append(args, f.Since)
	}
	// An EMPTY text must emit no LIKE at all. LIKE '%%' matches every row, so a
	// blanket LIKE would be a full scan of the whole project log that returns
	// exactly the rows the unfiltered query returns -- correct output, and a
	// cost that reads as a slow endpoint. The clause is conditional for that
	// reason, and TestAnEmptyQuerySearchesNothingRatherThanEverything kills it.
	if f.Text != "" {
		where = append(where, "(detail LIKE ? OR action LIKE ?)")
		args = append(args, "%"+f.Text+"%", "%"+f.Text+"%")
	}
	clause := " WHERE " + strings.Join(where, " AND ")

	// MaxOpenConns(1) (docs/PLAN.md rule 6): the COUNT cannot run while the rows
	// cursor is open, or the whole request deadlocks. Count first, then read --
	// both are single queries and neither holds a cursor while the other runs.
	var total int
	if err := d.QueryRowContext(ctx, `SELECT COUNT(*) FROM audit_log`+clause, args...).Scan(&total); err != nil {
		return AuditPage{}, err
	}

	rows, err := d.QueryContext(ctx, `
		SELECT id, project_id, actor_id, action, entity, entity_id, detail, created_at
		FROM audit_log`+clause+`
		ORDER BY created_at DESC, id DESC
		LIMIT ? OFFSET ?`, append(args, f.Limit, f.Offset)...)
	if err != nil {
		return AuditPage{}, err
	}
	defer rows.Close()
	// ... scan into []AuditLogEntry, then AFTER rows.Close() resolve the names.


## Verification command and expected output

make verify    # green: vet + 718 top-level tests + 148 subtests, exit 0, 10 packages
// enforced by a test that asserts the string is absent from the whole body.
**Verify**
go test ./internal/store/ -run 'Audit' -v -count=1 2>&1 | tail -40
expect `--- PASS` on each of A1's seven store tests, and specifically
`--- PASS: TestTheTotalIsTheFilteredTotalNotTheTableTotal`.
// privileged action nobody can read is not auditable. The project gate is
**Verify**
go test ./internal/httpapi/ -run 'Audit' -v -count=1 2>&1 | tail -40
## Step A3 — mutation gate
  test for it (`aria_busy_runtime_test.go`).
**Verify**
go test ./internal/httpapi/ -run 'AuditPage' -v -count=1
make verify && echo OK
The fixture seeds through **sqlite**, never through the endpoints under test: a
browser test whose data comes from the API cannot fail for the reason it exists.
| test | asserts |
make verify && make gates && make e2e
One per step, `domain: summary`, `make verify` green before each. `git add -A` is
   test can make. Both were reported SURVIVED on the first run, which is the

## RED/GREEN evidence

make verify    # green: vet + 718 top-level tests + 148 subtests, exit 0, 10 packages
not a RED — `phase3.md` S1.2 records a mutant that orphaned an import and failed to
`created_at`** — otherwise the tiebreak is unobservable and the mutant survives for
python3 -m pytest tests/e2e/audit_e2e.py -q     # expect 4 passed
One per step, `domain: summary`, `make verify` green before each. `git add -A` is
go test ./...                         9 packages, 747 top-level tests, 0 failed, exit 0
make e2e                              7 suites: 38+20+26+9+4+9 passed
the correct reading was **the fixture was inert, not that the mutant was
