# docs/plans/arena-weight.md — plan card

Source: `docs/plans/arena-weight.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

`docs/REMAINING.md` §30: step 1's rule had to damp RD and volatility as well as the rating (a 3e-06
copy of the "not against itself" rule had no test. Spec: `docs/specs/arena-weight-spec.md`.
Then update the measured numbers in `docs/REMAINING.md` and the three docs that quote the Go test
count, and re-run `python3 scripts/check_doc_numbers.py` → `OK … agree with the tree`.
- `docs/REMAINING.md` §30: the three places, the live measurement, the fix, the residual (RD on a
- `docs/specs/frontend-spec.md`: the log row names the weight.

## Copy-pasteable code / commands

func UpdateArenaRating(r, rd, sigma float64, games []Game, weight float64) ArenaRating {
	if weight <= 0 {
		// §12.3's gate refusing a throwaway account's influence, and §4's rule for a
		// zero-weight vote: a complete no-op, RD and volatility included. Leaving the
		// standard update would still let a mass of new accounts shrink the
		// uncertainty, and priority is scored on r - 2*RD, so collapsing RD is itself
		// a way to move a competitor up the board. ApplyPairwiseVote says this in the
		// same words; this function used to say `weight = 1`.
		return ArenaRating{R: r, RD: rd, Sigma: sigma}
	}
	nr, nrd, ns := Rate(r, rd, sigma, games, DefaultTau)
	if weight < 1 {
		// §5.1's "weight scales the update's influence", continuous below 1: the
		// comparison is one game and the weight scales how far the entry moves --
		// rating, RD and volatility alike. §4's "the RD/volatility update is always
		// standard" is superseded here: at weight 3e-06 a vote moved the rating by
		// 5e-04 and still collapsed RD 350 -> 290, and priority is scored on r - 2*RD.
		nr = r + weight*(nr-r)
		nrd = rd + weight*(nrd-rd)
		ns = sigma + weight*(ns-sigma)
	}
	return ArenaRating{R: nr, RD: nrd, Sigma: ns}
}

func gameCount(weight float64) int {
	if weight <= 0 {
		return 0 // an influence-free vote is not a comparison the entry played
	}
	n := int(weight)
	if n < 1 {
		return 1 // one comparison was made, even at 0.4
	}
	return n
}

// applyAgeGate multiplies §12.3's account-age ramp into a vote weight, LAST.
//
// Last is load-bearing and is why this is a helper rather than a line: the ramp is
// Sybil defence (§12.3), and a defence that any multiplier preceding it can cancel is
// not a defence. Four routes applied it four ways and a fifth did not apply it at all
// -- alternatives.go cast with the ungated weight, so a brand-new account's comparison
// counted in full on the one arena kind the panel can judge.
func (s *Server) applyAgeGate(ctx context.Context, actorID int64, weight *float64) {
	createdAt, err := s.Store.GetUserCreatedAt(ctx, actorID)
	if err != nil {
		return
	}
	*weight *= ranking.AgeGateMultiplier(ranking.AccountAgeDays(createdAt, float64(time.Now().Unix())))
}

## Verification command and expected output

weight left RD free to fall, and priority is scored on `r - 2*RD`, so the gate was half-inert in the
copy of the "not against itself" rule had no test. Spec: `docs/specs/arena-weight-spec.md`.
each have a RED proof: revert that change alone and name the test that goes red.
		// §12.3's gate refusing a throwaway account's influence, and §4's rule for a
Verify: `go test ./internal/ranking/ -run TestWeight -count=1` → `ok`.
Verify: `go test ./internal/store/ -run 'TestAZeroWeightVote|TestAFractionalWeight' -count=1` → `ok`
## Step 3 — the gate, applied last, on every vote route
Verify: `go test ./internal/httpapi/ -run 'VoteWeight|AgeGate|AlternativesVote' -count=1` → `ok`.
- `TestTheReplayAgreesOnAWeightedLog` — the existing agreement test grows a 0.25-weight vote and a
  created now, assert `weight: 0` in the response and identical ratings afterwards. RED with the gate
  applies the gate; the test pins it against a refactor).
Also extend the panel's log row to name the weight, so §5.2's audit view shows the number the gate acts
Verify: `go test ./... -count=1` → all pass; `make verify` → exit 0.
- `the alternatives route skips the age gate` — remove the `s.applyAgeGate(...)` call.
Verify: `python3 internal/mutate.py internal/store/arenas.go …` → `13/13 killed` → `16/16 killed`;
`make gates` → exit 0.
make verify   # → VERIFY_EXIT=0
Then update the measured numbers in `docs/REMAINING.md` and the three docs that quote the Go test
- SecondBrain note; the skills' lessons (`a gate that is applied N times is applied N-1 times`;

## RED/GREEN evidence

each have a RED proof: revert that change alone and name the test that goes red.
  `games` untouched for both entries and the `pairwise_votes` row exists. RED with `weight = 1`
  RED with scaling removed (the two deltas are equal).
  created now, assert `weight: 0` in the response and identical ratings afterwards. RED with the gate
on, with a UI mutant (`the vote log hides the weight`).
