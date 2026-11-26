# Page review 39 — `/projects/concord/board` with a session

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.

## Evidence

- Screenshots: `39-board-signed-in-1440.png`, `39-board-signed-in-390.png`, in this directory.
- Live DOM at both widths, with a client-side session: title
  `🐴 concord: Board — Concord` (27 chars), main 10,830 chars, h1
  `Board · concord`, 9 columns, 58 cards, 50 in inbox, filter input 40px,
  `Show all` button 28px, move selects 23px, `.kanban-board` scrollWidth 2648 /
  clientWidth 1120 (1440) and 350 (390), 0 document overflow.
- The page matches row 17's pre-fix measurements exactly. Row 17 already
  landed a scoped 44px fix on this branch (`4c7a153`); its guard passes from
  source. The live build still predates it.
- No signed-in-only control appeared for this throwaway account: it is not a
  project member, and the live board exposes the same move controls to every
  reader. Whether the server refuses an unauthorized move is an API question,
  not a reversible CSS change.

## Verdict: GOOD

- GOOD — h1, phase-gated columns, cards, filter and horizontal board scroll
  all render; 0 document overflow at both widths.
- BAD — filter 40px, `Show all` 28px, move selects 23px. Cost: already fixed in
  source (`4c7a153`); unblock is a deploy, not new code.
- BAD — move controls shown to a non-member; cost: API/product decision;
  NOT LANDED — needs an authorization experiment and an owner.

## Landed change

None for this row; the fix exists on the branch. Exact unblock for the live
page: deploy a build containing `4c7a153` (or the current board CSS), then
re-review; owner is the concord deploy owner.

Acceptance command and gate from the existing row-17 guard:

```
python3 -m unittest tests.unit.test_page_review_board -v
# Ran 3 tests in 0.198s — OK
```

That proves the source fix; it does NOT prove the live page is fixed.

Build/deploy deliberately not run: no code changed here; live site still
serves `065e0a9`. Compile on thinkcentre before any deploy.

Commit: 1362e02 (Done row 39 in `docs/plans/page-review-ledger.md`).
