# docs/plans/arena-verification.md — plan card

Source: `docs/plans/arena-verification.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

two bugs step 8 was written to catch are in `docs/REMAINING.md` §29.5.
Spec: `docs/specs/arena-verification-spec.md`. Written before any code. Every step ends with the exact
`tests/e2e/arena_e2e.py`: the three controls, asserting **positive** states (a verdict string, a log row
`tests/e2e/project_ui_mutants.py`: 3 new mutants (the verification fetch path, the log's field name, the
    /usr/bin/python3 -m pytest -p no:cacheprovider tests/e2e/harness_selftest_test.py -q   # 12 passed
    python3 tests/e2e/ui_mutants.py --only project.js                                      # 11/11 killed
`docs/REMAINING.md` §29 (the finding, with the measured drift), the header's measured-state line, the
live tracker's counts, `docs/specs/frontend-spec.md`, and the spec/plan statuses. Then:

## Copy-pasteable code / commands

// richArenaFixture builds the log the two rating paths have to agree on: three
// competitors, the permanent baseline (§6.3), both non-voting outcomes, a
// fractional weight, and two voters whose votes interleave in time.
func richArenaFixture(t *testing.T) (*DB, int64, []int64) { ... }

// rateArenaPair is the ONE place a comparison changes a rating.
//
// §5.1's update, its fractional-game treatment, and the games each side played
// are computed here so the incremental path (CastArenaVote -> applyGame) and the
// replay (replayArenaRatings) cannot disagree: they disagree by implementing one
// rule twice, which is exactly how the replay lost the baseline rule and froze
// `games` at 1.
func rateArenaPair(a, b ranking.ArenaRating, aScore, weight float64) (
	newA, newB ranking.ArenaRating, gamesA, gamesB int) {
	gamesA, gamesB = gameCount(weight), gameCount(weight)
	newA = ranking.UpdateArenaRating(a.R, a.RD, a.Sigma,
		repeatedGame(b, aScore, weight), weight)
	newB = ranking.UpdateArenaRating(b.R, b.RD, b.Sigma,
		repeatedGame(a, 1-aScore, weight), weight)
	return newA, newB, gamesA, gamesB
}

func gameCount(weight float64) int { n := int(weight); if n < 1 { return 1 }; return n }

// replayArenaRatings rebuilds every rating from the log WITHOUT writing: the
// verifier's read half. Returns ratings and games per entity id.
func (d *DB) replayArenaRatings(ctx context.Context, arenaID int64) (map[int64]ranking.ArenaRating, map[int64]int, error)

## Verification command and expected output

## Step 0 — the probe is not the test
and keep its content as the failing test; a probe left in the tree is a test nobody runs.
    go test ./internal/store/ -run TestZZExperiment -count=1   # want: "no tests to run"
## Step 1 — the RED test (before any fix)
test exists to find.
    go test ./internal/store/ -run 'TestTheReplay' -count=1
    gofmt -l internal/store/arenas.go && go build ./... && go test ./internal/store/ -run TestAVoteMovesBothRatingsInOppositeDirections -count=1
    go test ./internal/store/ -run 'TestTheReplay' -count=1
    # want: PASS, both paths identical to the cent
votes it agrees; then `UPDATE arena_entries SET r = r + 1` and it does not — the gate must be able to
    go test ./internal/store/ -run 'TestVerification' -count=1
    go test ./internal/httpapi/ -run 'TestArena' -count=1     # handler tests from the spec
    go test ./internal/store/ -run TestStoreExportInventory -count=1
    # want: the inventory demanding the three drop out of TEST-ONLY (they are routed now)
`VerifyArenaRatings` as live (the gate enumerates exported methods, so a new one has to be classified).
    go test ./internal/store/ -run TestStoreExportInventory -count=1 -v
    # want: 25 LIVE / 19 TEST-ONLY / 0 UNCALLED (numbers from the run, not from this plan)
`data-arena-verify="<id>"` controls, and `wireAlternativesPanel` fetches the three routes. The vote
Add its port to the suite registry the harness self-test checks, and ≥3 collected tests.
    make verify && make gates && make e2e

## RED/GREEN evidence

## Step 1 — the RED test (before any fix)
    /usr/bin/python3 -m pytest -p no:cacheprovider tests/e2e/harness_selftest_test.py -q   # 12 passed
