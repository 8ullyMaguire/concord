# docs/specs/audit-log-spec.md — plan card

Source: `docs/specs/audit-log-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

(`docs/HANDOFF.md` §"Things that will bite you" #8; the read-time filter; the author
`docs/KNOWN-ISSUES.md` records as an unresolved trap.
`MaxOpenConns(1)` (`docs/PLAN.md` rule 6): collect the rows, **close the cursor**, then
all 14 killed, and seven more in `tests/e2e/audit_ui_mutants.py` for the page,
Playwright, in `tests/e2e/audit_e2e.py`: the page renders, a filter narrows the list,

## Copy-pasteable code / commands

$ grep -rn "GetAuditLog" . --include='*.go' --include='*.py' --include='*.js' --include='*.html'
./internal/store/complaints.go:250:// GetAuditLog returns audit entries for a project.
./internal/store/complaints.go:251:func (d *DB) GetAuditLog(ctx context.Context, projectID int64) ([]AuditLogEntry, error) {

make verify && make gates && make e2e
git add -A && git commit
ssh thinkcentre 'cd /mnt/disk-important/personal/documents/code/projects/concord && make deploy'
ssh thinkcentre 'curl -s "localhost:8006/api/v1/projects/concord/audit?limit=3"'
# expect entries WITH actor_display_name and total -- not {"error":"not found"}

## Verification command and expected output

One definition. **Zero callers** — no handler, no route, no test, no page. Nothing can
| test | asserts |
| `TestAFilteredAuditLogExcludesWhatWasFilteredOut` | `action=` returns only that action — the seed writes two distinct actions so a filter returning everything cannot pass |
| `TestTheTotalIsTheFilteredTotalNotTheTableTotal` | this is the test that catches "paged correctly, counted wrong", which is the defect that looks correct on page 1 |
Four more came from the mutation gate reporting them SURVIVED, which is the
make verify && make gates && make e2e

## RED/GREEN evidence

| `TestAnEmptyQuerySearchesNothingRatherThanEverything` | `q=` empty ⇒ no LIKE; a `LIKE '%%'` mutant is caught by the count staying at the unfiltered total |
| `TestAnUnresolvedActorLeavesTheNameNullRatherThanFailing` | `actor_id` NULL → `null`, not a failed scan; a dangling id invents no name |
A green run that was never seen red is not evidence.
