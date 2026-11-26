# docs/plans/strategic-themes.md — plan card

Source: `docs/plans/strategic-themes.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Implements `docs/specs/strategic-themes-spec.md`. **Executed 2026-10-16**; the as-built record,
the deviations and what each mutation run proved are in `docs/REMAINING.md` §25. Every step ends
## Step 1 — migration `0028_theme_lifetime.sql`
File: `internal/db/migrations/0028_theme_lifetime.sql` (new).
// the term; the sum is recorded as docs/QUESTIONS.md Q2 because §366 names only themes.
4. `tests/e2e/settings_e2e.py` — a browser: propose → the proposal appears as pending → the
5. `tests/e2e/settings_ui_mutants.py` (new) + a Makefile e2e line — two mutants: the propose
6. `docs/REMAINING.md` §25 + the §24.7 correction (the *claim* that `strategic_themes` has no
   `docs/QUESTIONS.md` Q2 (the sum) and Q3 (the pain-side multiplier); the measured counts in

## Copy-pasteable code / commands

-- §366's expiry needs a number, and "the next release cycle" is a per-project judgement
-- rather than a constant: 0012 shipped strategic_themes with expires_at NOT NULL and no
-- writer, which is what a requirement looks like when the column lands before the clause
-- that fills it.
--
-- The charter owns it for the reason SolutionStableHours' comment gives: it encodes how
-- large a project is and how fast it moves. 90 days is a quarter, which is the smallest
-- release cadence the phrase "release cycle" plausibly means.
ALTER TABLE charters ADD COLUMN theme_lifetime_days REAL NOT NULL DEFAULT 90;

type StrategicThemeProposal struct {
	ID             int64   `json:"id"`
	ProjectID      int64   `json:"project_id"`
	ThemeTag       string  `json:"theme_tag"`
	ThemeNamespace string  `json:"theme_namespace"`
	WeightAfter    float64 `json:"weight_after"`
	Rationale      string  `json:"rationale"`
	Status         string  `json:"status"`
	ProposedBy     int64   `json:"proposed_by"`
	CreatedAt      float64 `json:"created_at"`
	DecidedAt      float64 `json:"decided_at"`
}

-- The live side needs the same one-row-per-tag identity the pending side got from
-- idx_theme_one_pending, or a renewal inserts a second row and ThemeWeightTotal counts the
-- tag twice.
CREATE UNIQUE INDEX idx_theme_identity ON strategic_themes(project_id, tag, namespace);

-- Consents are their own table for the reason strategic_weight_consents gives: counting
-- distinct consents by proposal id out of audit_log's JSON detail is a LIKE with no index.
CREATE TABLE strategic_theme_consents (
    proposal_id INTEGER NOT NULL REFERENCES strategic_theme_proposals(id) ON DELETE CASCADE,
    user_id     INTEGER NOT NULL REFERENCES users(id),
    consented_at REAL NOT NULL,
    PRIMARY KEY (proposal_id, user_id)
);

## Verification command and expected output

ranking wire is the thing the pass exists for — a route that creates themes which do not
**Verify:** `make build` → schema 28; `sqlite3 <fresh db> "select theme_lifetime_days from charters limit 1"` after creating a project → `90.0`.
**Verify:** `go test ./internal/store/ ./internal/governance/ -count=1` → ok.
**Verify:** `go test ./internal/store/ -run 'Theme' -count=1 -v` → the new tests pass (step 7
## Step 4 — the ranking wire (the point of the pass)
**Verify (the load-bearing one):**
go test ./internal/store/ -run 'TestARatifiedThemeMovesThePriorityScore' -count=1 -v
→ `--- PASS`, and the same test with the `+themeWeight` removed must fail (mutation arm in
| method | path | handler | gate |
**Verify:** `go test ./internal/httpapi/ -run 'TestEveryAPIRouteIsDeclaredWithAReaderOrAReason|TestEveryMutatingRouteIsGuarded' -count=1` → ok.
**Verify:** `node --check internal/httpapi/assets/js/settings.js` and the e2e in step 7.
**Verify:** `make verify` → 0; `make gates` → 0 survived; `make e2e` → 0, all mutants killed.

## RED/GREEN evidence

  "ratified"** (collapsing them reports a change that has not happened; §12.4's mutant).
