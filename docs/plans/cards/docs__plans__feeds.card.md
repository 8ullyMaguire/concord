# docs/plans/feeds.md — plan card

Source: `docs/plans/feeds.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Implements `docs/specs/feeds-spec.md`. Written 2026-10-04, before any code.
`tests/e2e/feeds_e2e.py`: the `<link rel="alternate" type="application/atom+xml">` that F3

## Copy-pasteable code / commands

// ListConsensusCallsForFeed returns a project's calls, newest first.
//
// It deliberately does NOT return a tally. §6.6 hides the running counts until the call
// closes, and a feed item is a durable copy held by a third-party aggregator that will
// resurface it years later -- publishing counts there would defeat the rule no matter how
// carefully the page obeys it. state is carried instead, and it is not a number: the
// item says the call is open, not how many have consented.
func (d *DB) ListConsensusCallsForFeed(ctx context.Context, projectID int64, limit int) ([]ConsensusCall, error) {
	if limit <= 0 || limit > 100 {
		limit = 50
	}
	rows, err := d.QueryContext(ctx, `
		SELECT id, project_id, feature_id, opened_by, opens_at, closes_at,
		       status, question, description, result, opened_early, closed_at
		FROM consensus_calls WHERE project_id = ?
		ORDER BY opens_at DESC LIMIT ?`, projectID, limit)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var out []ConsensusCall
	for rows.Next() {
		var c ConsensusCall
		// Nullable columns, because the schema says so: `result`, `question` and
		// `description` are all NULL for calls opened before those columns existed,
		// and `opened_early` is NULL unless §6.5's waiver was used. Scanning a NULL
		// into a bare string or bool fails the whole read, so one NULL question would
		// take down the entire feed.
		var question, description, result sql.NullString
		var openedEarly sql.NullBool
		var closedAt sql.NullFloat64
		if err := rows.Scan(&c.ID, &c.ProjectID, &c.FeatureID, &c.OpenedBy, &c.OpensAt,
			&c.ClosesAt, &c.Status, &question, &description, &result,
			&openedEarly, &closedAt); err != nil {
			return nil, err
		}
		c.Question, c.Description, c.Result = nullString(question), nullString(description), nullString(result)
		if openedEarly.Valid {
			v := openedEarly.Bool
			c.OpenedEarly = &v
		}
		if closedAt.Valid {
			v := closedAt.Float64
			c.ClosedAt = &v
		}
		out = append(out, c)
	}
	return out, rows.Err()
}

// nullString collapses sql.NullString to the *string the struct uses, so a NULL column
// and an absent one are the same thing rather than a pointer to "".
func nullString(n sql.NullString) *string {
	if !n.Valid {
		return nil
	}
	v := n.String
	return &v
}


go test ./internal/store/ -run 'ListConsensusCallsForFeed|DisplayNamesFor' -v

// Feed is a syndication document in either of two serialisations. RSS 2.0 and Atom 1.0
// differ in element names and in two required fields; they do not differ in content. Two
// hand-written templates would drift, and the drift would be silent, because a reader
// ignores what it does not recognise.
type Feed struct {
	Title       string
	SelfURL     string   // absolute; atom:link rel="self" and RSS <atom:link>
	AltURL      string   // the HTML page a human should read
	Description string
	Updated     time.Time
	Items       []FeedItem
}

type FeedItem struct {
	ID        string // absolute, stable, never reused
	Title     string
	Link      string // absolute
	Updated   time.Time
	Summary   string
	Author    string // display name only
	Categories []string
}

## Verification command and expected output

**Verify**
go test ./internal/store/ -run 'ListConsensusCallsForFeed|DisplayNamesFor' -v
expect: `--- PASS` on both, and `--- PASS: ListConsensusCallsForFeedOrdersNewestFirst`.
**Verify**
go test ./internal/httpapi/ -run 'Feed' -v
`TestAtomCarriesSelfLink`, `TestRSSAndAtomDatesUseTheRightFormat` — and a test that
**Verify**
go test ./internal/httpapi/ -run 'Feed' -v
**Mutation-verify it.** Replace the F4 item builder with one that includes
`store.ConsensusThresholdsSummary(...)`. The test must fail. A green test that was never
Add a mutation gate for `internal/httpapi/feeds.go`. Two mutants worth arming:
- a feed item that omits `Author` — killed by a test asserting a display name is present
- `limit` clamped to the wrong value — killed by a test seeding 60 rows and asserting 50.
make verify && make gates && make e2e

## RED/GREEN evidence

`store.ConsensusThresholdsSummary(...)`. The test must fail. A green test that was never
seen red here is not evidence.
