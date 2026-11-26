# docs/specs/membership-and-voting.md — plan card

Source: `docs/specs/membership-and-voting.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

No explicit file paths were recorded in the source document.

## Copy-pasteable code / commands

POST /api/v1/projects/concord/features/1/vote   ->  403 permission denied

role, _ := s.Store.GetRoleForProject(r.Context(), projectID, actorID)
if role == "guest" {
    mapError(w, store.ErrPerm)

if errors.Is(err, sql.ErrNoRows) {
    return "guest", nil
}

## Verification command and expected output

Every one of these is a claim that can be false, so each is a test:
10. Every fix is verified by reverting it and confirming the test fails.
confirming the named test fails.
| # | Claim | Test | Reverting the fix |
| 1 | A new account can vote in a project it did not create | `TestRegisteredUserCanVoteInProjectTheyDidNotCreate` | re-adding the guest gate fails it and 3 others |
| 6 | `/votes/next` no longer invites a vote it refuses | `TestFirstVoteIsPossible` | the guest gate fails it |

## RED/GREEN evidence

page text. Every status was 200 and "the page mentions Complaints" passed — the
