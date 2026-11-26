# docs/plans/contribution-feed.md — plan card

Source: `docs/plans/contribution-feed.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

**Spec:** `docs/specs/contribution-feed-spec.md`. **Plan written:** 2026-10-30.
**Milestones:** R9–R12 in `docs/PLAN-r4.md`.
### CF-1.1 Migration `internal/db/migrations/0030_repo_identity.sql`
`ALTER TABLE … ADD COLUMN` is the established shape here (`0009_project_visibility.sql`);
the `concord:preserve-columns-split` marker in `0008_project_delete_cascade.sql` means a
`sqlite3 ":memory:" ".read internal/db/migrations/0030_repo_identity.sql"` errors only on
`sqlite3 /tmp/c.db ".read internal/db/migrations/0030_repo_identity.sql" && sqlite3 /tmp/c.db "pragma table_info(projects)" | grep repo_url` → one row containing `repo_url`.
### CF-2.1 Migration `0031_work_items.sql`

## Copy-pasteable code / commands

-- Concord §4.5.6.1: the catalog never knew where a project lives, which is why no
-- surface could offer to contribute to one. repo_url is stated, never derived: a slug
-- guessed into a URL sends a stranger to somebody else's repository.

ALTER TABLE projects ADD COLUMN repo_url  TEXT;
ALTER TABLE projects ADD COLUMN repo_host TEXT
    CHECK (repo_host IS NULL OR repo_host IN ('forgejo','github','codeberg'));

ALTER TABLE project_metrics ADD COLUMN newcomer_response_hours REAL;
ALTER TABLE project_metrics ADD COLUMN newcomer_sample         INTEGER NOT NULL DEFAULT 0;

CREATE TABLE forge_events (
    id          INTEGER PRIMARY KEY,
    repo_full   TEXT NOT NULL,
    kind        TEXT NOT NULL
                CHECK (kind IN ('push','pr_opened','pr_closed','pr_review','pr_comment')),
    number      INTEGER,
    actor       TEXT NOT NULL DEFAULT '',
    at          REAL NOT NULL,
    received_at REAL NOT NULL,
    UNIQUE (repo_full, kind, number, actor, at)
);
CREATE INDEX forge_events_repo ON forge_events (repo_full, at);

// SetProjectRepo records where a project lives. repoHost is one of the three known
// forges; an unknown host is refused rather than stored, because the ingest switches on
// it and a typo would silently exclude the project from every fetch.
func (d *DB) SetProjectRepo(ctx context.Context, slug, repoURL, repoHost string) (Project, error) {
	fields, operr := parseRepoURL(repoURL)          // internal/store/repo_url.go, pure, table-tested
	if operr != nil {
		return Project{}, fmt.Errorf("%w: %s", ErrInvalid, operr)
	}
	if repoHost != fields.Host {
		return Project{}, fmt.Errorf("%w: host %q disagrees with URL %q", ErrInvalid, repoHost, repoURL)
	}
	id, err := d.projectIDBySlug(ctx, slug)
	if err != nil {
		return Project{}, err
	}
	if _, err := d.ExecContext(ctx,
		`UPDATE projects SET repo_url=?, repo_host=?, updated_at=? WHERE id=?`,
		fields.URL, fields.Host, float64(time.Now().Unix()), id); err != nil {
		return Project{}, fmt.Errorf("set repo: %w", err)
	}
	return d.GetProject(ctx, slug)
}

// ListProjectsWithRepo returns every project with a repository, for the ingest. It is not
// visibility-filtered: an unlisted project still gets its metrics synced, and filtering
// here would leave it permanently unmeasured.
func (d *DB) ListProjectsWithRepo(ctx context.Context) ([]ProjectForge, error)

[
  {"slug": "ao3downloader", "repo_url": "https://github.com/Armored-Dragon/AO3Downloader", "repo_host": "github"}
]

## Verification command and expected output

Rules that apply to every ticket: `make verify` green before commit; a new store method
with no HTTP caller is not shipped (§27's export inventory gate fails it); every mutation
of the 3-file contract below is accompanied by a test that fails without it — proved by
**Verify:** `go test ./internal/db -run TestMigrate -count=1` → `ok`; and
`cmd/forgeseed` refuses the file unless every slug resolves (exit 1, naming the misses)
**Verify:** `go run ./cmd/forgeseed -file seed/forge_repos.json -dry-run` → a line per
and exit 0 (idempotent by construction: `SetProjectRepo` with the same values writes the
One pass over `ListProjectsWithRepo`, per host a `fetchMetrics(ctx, repo) (discovery.Metrics, forgeFacts, error)`:
  Unauthenticated is 60 req/h — one pass over 74 repos is under that; a token
`-only slug[,slug]`, `-rate 1s`. Exit non-zero if any project failed, printing
**Verify:**
### CF-1.5 Gate: `internal/httpapi/health_sort_test.go`
Pins invariant 2 of the spec: seed two projects, one measured and one not, and assert
`min_health=0.5` returns exactly the measured one — **and assert that it fails against
test file (a comment-documented control, the way `arena_verification` proved its own gap).
A test that passes on unfixed code is not evidence.
`requireWriteActor` + consent gate apply as everywhere else. `ErrDuplicate → 409` is
**Verify:** `python3 seed/concord_import_100_ideas.py --dry-run` prints `origin=seed` per
labels a time budget as a capability — a label bug no test would catch unless it names the
label. **Test:** `TestClassifyTimeBudgetIsMaturity` in `finder_test.go` asserting both the

## RED/GREEN evidence

Rules that apply to every ticket: `make verify` green before commit; a new store method
`-only slug[,slug]`, `-rate 1s`. Exit non-zero if any project failed, printing
`FAILED <slug>: <error>` per line; a failure must not write zeros (§4.5.6.1's rule and the
