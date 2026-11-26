# docs/specs/arena-weight-spec.md — plan card

Source: `docs/specs/arena-weight-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

left alone are in `docs/REMAINING.md` §30.

## Copy-pasteable code / commands

sqlite> SELECT COUNT(*) total, SUM(CASE WHEN weight<1 THEN 1 ELSE 0 END) fractional FROM pairwise_votes;
2|2

## Verification command and expected output

§12.3, on the account-age gate:
> **New-account gate:** a vote weight ramps from zero over the account's first days, so **a throwaway
The second sentence is derived from the first: the gate works by making `weight` small, and it is only
   `AgeGateMultiplier` returns for an account minutes old, and what its own test asserts
   (*"brand new account has no weight" → 0.0*) — is updated as a **full-weight** voter. The gate is not
3. **One vote route never applies the gate at all.** `alternatives.go` computes
account-age gate does not change the outcome. This is the same class as §29: a rule implemented once in
  `ApplyPairwiseVote`. The vote is still written: §5.2 makes the log append-only, and §12.3's gate
  RD/volatility update is always standard", and implementing that sentence literally left the gate
- **The age gate multiplies last, on every vote route**, through one helper: §12.3's defence must not be
  cancellable by the multiplier that precedes it, and a gate that five routes apply four different ways
  is a gate that one of them will not apply.
- **§5.1's `cap`** (`charter.VoteWeightCap`) stays where it is: it bounds the weight, and the gate is
  applied after it so a new account's weight is at or below what the gate alone allows.
- `go test ./internal/ranking/ ./internal/store/ ./internal/httpapi/` — the engine's weight rule, the
- Red proofs, each by reverting the fix alone: `weight <= 0 { weight = 1 }` restored → the no-op test
  fails; the delta scaling removed → the half-weight test fails; the gate line removed from
  `alternatives.go` → the route test fails.
  full game*, *the alternatives route skips the age gate*.

## RED/GREEN evidence

- Red proofs, each by reverting the fix alone: `weight <= 0 { weight = 1 }` restored → the no-op test
