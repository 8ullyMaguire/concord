# Page review 28 — `/projects/concord/lists/2`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 28.

## Evidence

- Screenshots: `28-list-detail-1440.png`, `28-list-detail-390.png` (before) and
  `28-list-detail-candidate-1440.png`, `28-list-detail-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: Delightful fediverse software — Concord`
  (51 chars); main 35,224 chars; 463 server-rendered `ul.entries > li` rows
  followed by `#list-root` with 25 paginated, grouped JS rows; 0 h1, one h2
  (JS title) plus eight category h3s; 0 document overflow.
- The 463-row server copy measured 12,125px tall at 1440 and **25,491px** at
  390, with `#list-root` starting at y=12,536 / y=26,403. Both copies were
  visible; document height 18,622 / 36,350px. `list.js` already paginates at
  `PAGE_SIZE = 25` and dedupes its own view by title; the flat server copy was
  simply never removed after the JS view rendered.
- Duplicate rows in the flat copy: `Kitsune/Microblogging` x2,
  `fedialgo/Tools and utilities` x2. The JS view dedupes by title.
- The baseline's 107,730px height is lower (18,622/36,350) but still dominated
  by the duplicate copy.

## Verdict: BAD

- GOOD — full membership with category and rating, grouped/paginated JS view,
  comparison panel, 0 overflow; baseline pagination partially fixed in JS.
- BAD — every entry rendered twice (463 flat + 25 interactive). Cost to change now: 20 minutes.
- BAD — no h1 (0); cost: 20 minutes; NOT LANDED in this row to keep the change coherent.
- BAD — long single-paragraph description pushes all entries below the fold at
  390px (viewport 844px, first entry y≈896 before, y≈880 after); cost: half a day
  including a copy/disclosure decision; NOT LANDED — product call.
- SUGGESTION — right-align ratings and chip the `updated …` text; product copy;
  NOT LANDED.

## Landed change

One guarded line in `list.js::renderView()`: after `root.removeAttribute("aria-busy")`,
remove `main.container > ul.entries` if present. The server still emits the full
list for readers without JavaScript; the flat copy is removed only once the
interactive view is drawn. No data, JS pagination/dedupe, markup or CSS changed.

Decision recorded: remove the duplicate, not the description — the latter is a
product copy call and would change what readers see without a reversible test.

Candidate DOM injected into the live page, before → after:

| width | static rows | JS rows | static height | #list-root y | main text | doc height | overflow |
|---|---|---|---|---|---|---|---|
| 1440 | 1 (463 rows) → 0 | 25 → 25 | 12,125→0px | 12,536→379px | 35,224→9,107 chars | 18,622→6,465px | 0 → 0 |
| 390 | 1 (463 rows) → 0 | 25 → 25 | 25,491→0px | 26,403→880px | 35,224→9,107 chars | 36,350→10,826px | 0 → 0 |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_list_detail -v
# RED:  3 tests, 2 FAILED (removal absent; server fallback assertion needed the builder tuple)
# GREEN: Ran 3 tests in 0.180s — OK
```

Build/deploy deliberately not run: JS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 538213f (see the Done entry in `docs/plans/page-review-ledger.md`).
