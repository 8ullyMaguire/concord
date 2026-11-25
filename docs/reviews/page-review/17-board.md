# Page review 17 — `/projects/concord/board`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 17.

## Evidence

- Screenshots: `17-board-1440.png`, `17-board-390.png` (before) and
  `17-board-candidate-1440.png`, `17-board-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: Board — Concord` (27 chars);
  h1 `Board · concord`; **9 columns** with counts inbox 50, triaged 0,
  solution_draft 0, consensus 0, ready 0, in_progress `0 / WIP 3`,
  review `0 / WIP 4`, done 0, rejected 8 — 58 cards total; 0 pager controls;
  document overflow 0. `.kanban-board` has `overflow-x:auto` with
  scrollWidth 2648 / clientWidth 350 at 390px, so the columns are reachable.
  The vision claim of unreachable horizontal overflow is contradicted by DOM.
- Filter input measured 895x40 (1440) / 271x40 (390); move selects 254x23;
  both below the 44px tap target.
- Card labels are `Feature #1892` etc. `board.js` builds titles from the first
  `/features` page only (50 items). The API walk to reach feature id 1892 took
  **8 pages** (ids 5755→1911 on pages 1–7, id 1892 on page 8). This is a real
  data-loading defect, not a CSS issue; NOT LANDED here.

## Verdict: BAD

- GOOD — phase-gated columns with real counts and WIP limits, a working title
  filter, per-card move controls, no document overflow and a reachable 9-column
  scroller.
- BAD — filter 40px and move selects 23px tall. Cost to change now: 15 minutes.
- BAD — 50 inbox cards show numeric ids because only the first 50 features are
  fetched. Cost: half a day including a cursor-walk or an API by-ids endpoint;
  NOT LANDED — needs a reversible JS change with a live proof.
- UGLY — 58 cards with 50 inline "Move … out of inbox" sentences and selects;
  the label duplicates the input placeholder "Filter cards by title". Cost: a
  day including a card-menu redesign; NOT LANDED.
- SUGGESTION — humanise `solution_draft` / `in_progress` column names and show
  "N of 50 shown" while filtering; product call; NOT LANDED.

## Landed change

Two scoped CSS rules: `.board-controls input[type=search] { min-height: 44px }`
and `#kanban-board select[id^="mv-"] { min-height: 44px }`. No JS, board data,
card markup or filter behaviour changed.

Decision recorded: fix the measured tap targets first; the title lookup needs a
pagination walk (8 pages measured) and belongs in a separate, provable JS change.

Candidate DOM injected into the live page, before → after:

| width | filter height | move select height | columns | cards | overflow | main height |
|---|---|---|---|---|---|---|
| 1440 | 40→44px | 23→44px | 9 | 58 | 0 → 0 | 8519→9583px |
| 390 | 40→44px | 23→44px | 9 | 58 | 0 → 0 | 8657→9722px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_board -v
# RED:  3 tests, 2 FAILED (both 44px rules absent; board hooks guard passed)
# GREEN: Ran 3 tests in 0.264s — OK
```

Build/deploy deliberately not run: CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 4c7a153 (see the Done entry in `docs/plans/page-review-ledger.md`).
