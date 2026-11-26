# docs/plans/notifications.md — plan card

Source: `docs/plans/notifications.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

# Plan — the author's inbox (docs/specs/notification-spec.md)
1. `internal/db/migrations/0039_notifications.sql`: the table, two indexes, the CHECK on kind.
13. Write the transcript into `docs/REMAINING.md` and move the §8 item in `HANDOFF.md` from

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

   Verify: `make build && ./bin/concord -migrate-only` on a copy, or `go test ./internal/db/` —
   the migrations test runs the chain from empty.
   Verify: `go build ./...` (nothing calls it yet, which is the point — the shape lands first).
   Verify: `TestRemovingAFeatureNotifiesItsAuthor`, `TestAModeratorIsNotNotifiedOfTheirOwnDecision`.
   Verify: `TestRejectingAComplaintNotifiesItsAuthor`; `TestARolledBackRemovalNotifiesNobody`
5. `store/guest.go` `foldColumns`: both columns. The fold gate fails until this is done, which
   Verify: `TestEveryColumnThatCarriesAUserIsFolded`.
   (the write-guard gate demands a guard call, and the guard is also the 401).
   Verify: `TestTheInboxIsOnlyEverYourOwn` — stranger's id is 404 and their `read_at` unchanged.
   Verify: `TestTheHeaderBadgeIsTheReadersOwnCount`, `TestMarkingAllReadClearsTheBadge`.
10. `make verify` (fmt, vet, tests, docs-check, e2e-sync), `make e2e`, `make gates`.

## RED/GREEN evidence

No RED/GREEN evidence was recorded in the source document.
