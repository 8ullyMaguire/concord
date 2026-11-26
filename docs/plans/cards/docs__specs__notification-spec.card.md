# docs/specs/notification-spec.md — plan card

Source: `docs/specs/notification-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Status: specified 2026-11-12. Closes the last item of `docs/specs/moderation-spec.md` §8 and
the first of the three owed items in `docs/HANDOFF.md`.
   transcript pasted into `docs/REMAINING.md`.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

   `go test ./internal/store -run TestRemovingAFeatureNotifiesItsAuthor -v`
2. A rolled-back removal writes none: same test file, `TestARolledBackRemovalNotifiesNobody`.

## RED/GREEN evidence

be false while the suite is green:
