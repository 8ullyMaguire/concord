# docs/specs/consensus-page-spec.md — plan card

Source: `docs/specs/consensus-page-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

| `overridden` | a maintainer | same, and it is the DIRECT route: §6.6's 80% override window (§20, `docs/specs/override-window-spec.md`) is the ballot that answers a block without anyone recording a status, and the status is what a maintainer records when the window is not the answer |

## Copy-pasteable code / commands

if cc.Participants < QuorumThreshold(cc.Eligible, c) { return ResultInsufficientQuorum }

{ "call": { "id": 1, "project_id": 1, "feature_id": 0, "opened_by": 1,
            "opens_at": 1750000000, "closes_at": 1750600000, "status": "open",
            "result": null, "summary": null, "created_at": 1750000000,
            "question": "Should we adopt X?", "description": null,
            "solution_id": null, "opened_early": null, "early_reason": null,
            "outcome": null, "fallback_to_solution_id": null },
  "positions": [ { "call_id": 1, "user_id": 2, "position": "consent",
                   "reason": "", "updated_at": 1750000100 } ],
  "objections": [ { "id": 1, "call_id": 1, "user_id": 3, "principle": "...",
                    "violation": "...", "remedy": "...", "status": "open",
                    "created_at": 1750000200 } ],
  "tally": { "consent": 1, "abstain": 0, "stand_aside": 0, "block": 0,
             "participants": 1, "eligible": 3, "quorum_required": 2,
             "support_ratio": 0.33, "decisive_ratio": 1,
             "support_required": 0.5, "decisive_required": 0.7,
             "reluctant": 0, "open_objections": 0 } }

## Verification command and expected output

Fixed in `b8d7b87`, with a regression test that fails when the fix is removed.
| `withdrawn` | the objector, or a maintainer | the block is the objector's to drop. Neither role nor membership is required to withdraw: the gate on RAISING a block is being an eligible collaborator (§8.2), and dropping your own asks for less than that |
**A close records a verdict; it never overrides.** §6.6's pass conditions end with "No
pass and still fall back to #2, which is why the two live in separate columns and why both
  mutation gate — the index is named by what it is, not by that number.)

## RED/GREEN evidence

No RED/GREEN evidence was recorded in the source document.
