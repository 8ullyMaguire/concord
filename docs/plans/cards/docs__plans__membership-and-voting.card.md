# docs/plans/membership-and-voting.md — plan card

Source: `docs/plans/membership-and-voting.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Update `docs/specs/membership-and-voting.md` with a Result section stating what

## Copy-pasteable code / commands

// JoinProject enrols a user as a contributor in a project.
//
// It is deliberately not "SetRole": an existing membership is never modified.
// Enrolment is a side effect of taking part, so re-running it must be a no-op
// and must never demote a maintainer who files a complaint. ON CONFLICT DO
// NOTHING is load-bearing here, not a shortcut.
func (d *DB) JoinProject(ctx context.Context, projectID, userID int64) error {
	_, err := d.ExecContext(ctx, `
		INSERT OR IGNORE INTO members (project_id, user_id, role, joined_at)
		VALUES (?, ?, 'contributor', ?)`,
		projectID, userID, float64(time.Now().Unix()))
	if err != nil {
		return fmt.Errorf("join project: %w", err)
	}
	return nil
}

// IsFeatureAuthor reports whether userID proposed featureID.
//
// Voting on your own feature is refused because Glicko-2 has no way to
// discount it: a rating inflated by its author's own vote is not a measurement
// of anyone else's preference, and the inflation is unbounded.
func (d *DB) IsFeatureAuthor(ctx context.Context, featureID, userID int64) (bool, error) {
	var authorID int64
	err := d.QueryRowContext(ctx,
		`SELECT author_id FROM features WHERE id = ?`, featureID).Scan(&authorID)
	if errors.Is(err, sql.ErrNoRows) {
		return false, fmt.Errorf("feature %d: %w", featureID, ErrNotFound)
	}
	if err != nil {
		return false, fmt.Errorf("load feature author: %w", err)
	}
	return authorID == userID, nil
}

go build ./... && gofmt -l internal/store/membership.go

## Verification command and expected output

verification must print the exact expected line before the next step starts.
**Verify:**
Expected: no output at all. Any file listed is unformatted — run `gofmt -w`.
**Verify:**
go build ./... && go test ./internal/httpapi/ -timeout 120s
Expected: `ok ... internal/httpapi` and **no** existing test newly failing. If a
test asserted that a guest is refused, it must now assert the specific reason.
New file `internal/httpapi/membership_test.go`. Each test names the defect:
| Test | Asserts |
# 1. run it, see it pass
go test ./internal/httpapi/ -run TestRegisteredUserCanVote -v
A test that has not been seen to fail against the bug is not evidence.
**Verify:**
go test ./internal/httpapi/ -timeout 120s -v 2>&1 | grep -c '^--- PASS'
**Verify:**
go test ./internal/httpapi/ -run TestRankPage -v
Test that the page references `rank.js`, that all five outcome strings are
**Verify:**
go test ./internal/httpapi/ -run TestRankingPage -v
**Verify:**

## RED/GREEN evidence

No RED/GREEN evidence was recorded in the source document.
