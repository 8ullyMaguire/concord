# docs/specs/merge-gate-spec.md — plan card

Source: `docs/specs/merge-gate-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Follows `docs/concord-spec-r4.md` §5.7 (Code Review and Merge Confirmation), §6.3
- `tests/e2e/merge_e2e.py` — the page: the gate is rendered for a seeded merge
- Every gate is mutated to prove it can fail (see §7 of `docs/REMAINING.md` §16).

## Copy-pasteable code / commands

$ grep -rn 'CheckMergeGate' --include=*.go .
./internal/governance/governance.go:264:func CheckMergeGate(approvals, eligible int, reviewerApproval bool, c Charter) MergeGate {
./internal/governance/governance_test.go:140:	g := CheckMergeGate(1, 10, true, c)

--- FAIL: TestAMergeWithNoApprovalsIsRefused
    a merge with zero confirmations was executed: 200 map[status:merged]
--- FAIL: TestAMergeIsRefusedToSomebodyOutsideTheProject
    an account with no membership in the project executed a merge: map[status:merged]
--- FAIL: TestAnAuthorCannotConfirmTheirOwnMergeRequest
    the author confirmed their own merge request: map[status:approved]
--- FAIL: TestAMergeRequestCannotBeExecutedThroughAnotherProject
    a merge request of project merge-project was executed through project
    some-other-project: map[status:merged]
--- FAIL: TestTheMergeListReportsTheGateAndItsShortfall
    the list item carries no gate: map[author_id:2 feature_id:1 id:1 … status:open …]
--- FAIL: TestAReviewerApprovalIsNotJustAnyApproval
    two contributor confirmations and no reviewer passed a charter that requires
    reviewer approval (reviewer): map[status:merged]

{"id": 1, "project_id": 1, "feature_id": 1, "author_id": 2, "title": "…",
 "status": "open", "opened_at": 1792100533,
 "gate": {"approvals": 1, "needed": 2, "eligible": 3, "quorum_ok": false,
          "reviewer_ok": false, "requires_quorum": true, "passed": false}}

## Verification command and expected output

# The merge gate: §5.7's confirmation rule, wired
It had exactly one caller, in its own test file:
    the list item carries no gate: map[author_id:2 feature_id:1 id:1 … status:open …]
## 3. The gate, as implemented
  should stop holding the gate open. (c) is the schema's own `PRIMARY KEY (mr_id,
- **The gate passes** when `QuorumOK && ReviewerOK`, i.e. `governance.MergeGate.Passed()`
| execute | role ≥ contributor, the request must belong to the project in the URL, its status must be `open`, **and** the gate must pass |
excludes every outsider, and the gate — not the button-presser — is the authority.
`GET /api/v1/projects/{slug}/merge` returns the same rows plus a `gate` object, so no
 "gate": {"approvals": 1, "needed": 2, "eligible": 3, "quorum_ok": false,
and where the gate becomes visible instead of being a refusal with no explanation:
- one row per merge request: title, status, opened date, and the gate as
  refusal message shown verbatim when the gate is unmet;
- `go test ./internal/store/ -run TestMergeGate -count=1` — the arithmetic: the
- `go test ./internal/httpapi/ -run 'TestAMerge|TestAnAuthor|TestTheMergeList|TestTheCharter|TestTwoConfirmations|TestAReviewerApproval' -count=1`
- `tests/e2e/merge_e2e.py` — the page: the gate is rendered for a seeded merge
  request; the merge button refuses while the gate is unmet and the server's message
- Every gate is mutated to prove it can fail (see §7 of `docs/REMAINING.md` §16).
   this rule required eligibility for the act and broke that test, which is how the
3. **The gate lives in the store, not the handler.** `CloseConsensusCall` sets the

## RED/GREEN evidence

flag, and `Passed() = QuorumOK && ReviewerOK`. `governance_test.go` pins all four
pre-fix tree. Six of its eight tests failed, and the failures are the defects:
    two contributor confirmations and no reviewer passed a charter that requires
The two that passed are the ones that must keep passing: the charter's dropped
- **The gate passes** when `QuorumOK && ReviewerOK`, i.e. `governance.MergeGate.Passed()`
          "reviewer_ok": false, "requires_quorum": true, "passed": false}}
