# docs/plans/complaint-links.md — plan card

Source: `docs/plans/complaint-links.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

# Plan — the extra complaint link (spec `docs/specs/complaint-links-spec.md`)
File: `tests/e2e/feature_e2e.py` — one test: seed a feature with one linked complaint and a second
File: `tests/e2e/feature_ui_mutants.py` — two mutants:
Verify: `make e2e` → the suite passes and the mutants are killed; `tests/e2e/harness_selftest_test.py`
stays green (the count in `docs/REMAINING.md` is machine-checked).
- `docs/REMAINING.md` §26 (as-built: what shipped, the cross-project defect the pass found in the
- `docs/specs/frontend-spec.md` §3.4: the attach control in the feature page's required content.
- `docs/QUESTIONS.md`: Q4 (no unlink; a feature must keep ≥1).
- `docs/REMAINING.md` §8 header line: the new counts.
Verify: `python3 scripts/check_doc_numbers.py` → OK; `make verify` → exit 0.

## Copy-pasteable code / commands

// LinkComplaint attaches a validated complaint to an existing feature (§354's extra link).
//
// projectID is a parameter rather than something the caller checks because a feature id and a
// complaint id are both GLOBAL: this function's whole body is "turn two ids into a row", and
// without the project it will join a feature in one project to a complaint in another. It is
// the same defect the nested complaint routes had -- a route that reads one id and acts on
// another -- one layer lower, where no route-level check can reach it.
//
// Idempotent: INSERT OR IGNORE, so a retried request leaves one row. The complaint must be
// `validated`; an open complaint is evidence nobody has accepted yet.
func (d *DB) LinkComplaint(ctx context.Context, projectID, featureID, complaintID int64) error {
	f, err := d.GetFeature(ctx, featureID)
	if err != nil {
		return err
	}
	if f.ProjectID != projectID {
		return fmt.Errorf("%w: feature %d is not in project %d", ErrNotFound, featureID, projectID)
	}
	c, err := d.GetComplaint(ctx, complaintID)
	if err != nil {
		return err
	}
	if c.ProjectID != projectID {
		return fmt.Errorf("%w: complaint %d is not in project %d", ErrNotFound, complaintID, projectID)
	}
	if c.Status != "validated" {
		return fmt.Errorf("%w: complaint must be validated to link", ErrInvalid)
	}
	now := float64(time.Now().Unix())
	if _, err = d.ExecContext(ctx,
		`INSERT OR IGNORE INTO feature_complaints (feature_id, complaint_id) VALUES (?, ?)`,
		featureID, complaintID); err != nil {
		return err
	}
	_, err = d.ExecContext(ctx, `UPDATE features SET updated_at=? WHERE id=?`, now, featureID)
	return err
}

// §354's extra link: a second complaint that bears on a feature already built. The GET
// beside it is the read; this is the write, and the ids are proved to be in one project
// twice over -- once here and once in the store, where the row is made.
r.Post("/api/v1/projects/{project_id}/features/{id}/complaints", s.handleLinkComplaint)

{Match: "/api/v1/projects/{project_id}/features/{id}/complaints", Reader: "feature.js",
	Anchor: `data-attach-complaint="' + esc(l.id) + '">Attach</button>`, Routes: 2,
	Note: "§354's extra link: the write, and the read that proves what it did"},

## Verification command and expected output

route before the store guard would ship the cross-project join the pass exists to close.
Verify: `go build ./... && go vet ./...` → exit 0, no output.
File: `internal/store/complaint_links_test.go` (new). Five claims, one test each, over a fixture
Verify: `go test ./internal/store/ -run LinkComplaint -count=1 -v` → 5 PASS.
Verify: `go build ./... && go test ./internal/httpapi/ -run 'Route|Reader' -count=1` → the reader
inventory gate goes RED naming the features row (`Routes: 16` against 17 measured). Bump that row
Then `go test ./internal/httpapi/ -run Reader -count=1` → PASS.
Verify: `go test ./internal/httpapi/ -run LinkComplaint -count=1 -v` → PASS with no fixture errors.
Verify: `node --check internal/httpapi/assets/js/feature.js` → exit 0.
## Step 6 — the browser test and the UI mutants
File: `tests/e2e/feature_e2e.py` — one test: seed a feature with one linked complaint and a second
validated, unlinked complaint; open the feature page; assert the select offers the second and not
the first; click Attach; assert the count in the section header went from 1 to 2 AND the new
Verify: `make e2e` → the suite passes and the mutants are killed; `tests/e2e/harness_selftest_test.py`
- `docs/REMAINING.md` §26 (as-built: what shipped, the cross-project defect the pass found in the
Verify: `python3 scripts/check_doc_numbers.py` → OK; `make verify` → exit 0.

## RED/GREEN evidence

suite files, 35/35 UI mutants, 17 Go mutant arms / 122 mutants, schema 29, 82 tables.
inventory gate goes RED naming the features row (`Routes: 16` against 17 measured). Bump that row
stays green (the count in `docs/REMAINING.md` is machine-checked).
