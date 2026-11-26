# docs/plans/consensus-page.md — plan card

Source: `docs/plans/consensus-page.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

**Written 2026-10-04**, from `docs/specs/consensus-page-spec.md`. Steps are ordered so
**Files:** `tests/e2e/consensus_e2e.py` (new), `Makefile` (edit — add the suite)
python3 -m pytest -p no:cacheprovider tests/e2e/consensus_e2e.py -q
- `docs/plans/consensus-page.md`: mark each step `[DONE]` as it lands.
- `docs/plans/phase3.md`: add a line under S1 noting the Consensus page shipped.
python3 -m pytest -p no:cacheprovider tests/e2e/consensus_e2e.py -q

## Copy-pasteable code / commands

// TallyConsensus builds a call's counts without closing it.
//
// Split out of CloseConsensusCall because the counts are needed for an OPEN call:
// the Consensus page has to show quorum progress while the call is still running, and
// before this the only way to get them was to close it. CloseConsensusCall now calls
// this, so the numbers a page shows mid-call and the numbers a close evaluates are
// the same computation -- not two copies that can drift.
func (d *DB) TallyConsensus(ctx context.Context, c ConsensusCall) (governance.ConsensusCounts, error) {
	positions, err := d.GetPositions(ctx, c.ID)
	if err != nil {
		return governance.ConsensusCounts{}, err
	}
	var counts governance.ConsensusCounts
	for _, p := range positions {
		counts.Participants++
		switch p.Position {
		case "consent":
			counts.Consent++
		case "stand_aside":
			counts.StandAside++
		case "block":
			counts.Block++
		case "abstain":
			counts.Abstain++
		}
	}
	objections, err := d.GetObjections(ctx, c.ID)
	if err != nil {
		return governance.ConsensusCounts{}, err
	}
	for _, o := range objections {
		if o.Status == "open" {
			counts.OpenObjections++
		}
	}
	eligible, err := d.EligibleCollaboratorCount(ctx, c.ProjectID)
	if err != nil {
		return governance.ConsensusCounts{}, fmt.Errorf("eligible collaborators: %w", err)
	}
	counts.Eligible = eligible
	return counts, nil
}

	counts, err := d.TallyConsensus(ctx, c)
	if err != nil {
		return ConsensusSummary{}, err
	}

gofmt -l internal/store/ && go test ./internal/store/ -run Consensus
# expect: ok  	git.polarisocial.xyz/concord/concord/internal/store

## Verification command and expected output

command and its expected output.
**Verify:**
gofmt -l internal/store/ && go test ./internal/store/ -run Consensus
**Verify:**
go build ./... && go test ./internal/httpapi/ -run Consensus
| test | asserts |
the real endpoint (`POST .../position`) rather than inserting rows, so the test also
**Verify:**
go test ./internal/httpapi/ -run Consensus -v 2>&1 | grep -E '^(---|ok|FAIL)'
# expect 4x --- PASS
- `textContent` for **every** authored string. There is a test
**Verify:**
Manual gate: both ratios visible and differently valued; four position buttons; the
`page.errors` listener asserted empty on every test.
**Verify:**
## Step C6 — Mutation gate  [DONE]
**Two gates, 4/4 each: `store/consensus.go` and `governance/governance.go`. Two deviations from the plan text, both because it was wrong about the tree: there is no `internal/store/consensus_test.go` (it is `consensus_solutions_test.go`), and one planned mutant -- `Participants += 2` -- is unkillable, because `positions` is keyed on `(call_id, user_id)` so no test can distinguish it. Replaced with the abstention rule, which is observable and which needed a new test.**
**Verify:**
**A survivor means the TEST is wrong, not the code.** Investigate before weakening an
make verify && make e2e && make gates

## RED/GREEN evidence

it named a file or a mutant that does not exist, which is the useful signal.
**TallyConsensus extracted; CloseConsensusCall calls it. Full store suite green.**
# expect: 7 passed
**Two gates, 4/4 each: `store/consensus.go` and `governance/governance.go`. Two deviations from the plan text, both because it was wrong about the tree: there is no `internal/store/consensus_test.go` (it is `consensus_solutions_test.go`), and one planned mutant -- `Participants += 2` -- is unkillable, because `positions` is keyed on `(call_id, user_id)` so no test can distinguish it. Replaced with the abstention rule, which is observable and which needed a new test.**
# expect: 9 passed
