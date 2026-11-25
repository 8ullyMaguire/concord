# Page review 27 — `/projects/concord/lists`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 27.

## Evidence

- Screenshots: `27-lists-1440.png`, `27-lists-390.png` (before) and
  `27-lists-candidate-1440.png`, `27-lists-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: Lists — Concord` (27 chars);
  main 1193 chars; 2 cards (`Delightful fediverse software`,
  `Adult network arena — creators, sites, platforms`), each with description,
  `instance-wide` + `open` badges and relative update time; 2 h3 titles and
  **0 h1**; grid two columns at 1440 (`repeat(2, 1fr)`), one column at 390;
  document overflow 0 at both widths.
- Card title links measured 25px at 1440 and 25/48px at 390.
- The baseline's "two unstyled text dumps" is fixed: cards, chips and badges exist.
- Vision claimed sideways overflow at 390px; DOM measured 0, so no overflow defect is recorded.

## Verdict: GOOD

- GOOD — two styled cards with scannable titles, descriptions, chips and metadata;
  responsive grid; 0 overflow; instance-wide lists labelled inside a project scope.
- BAD — no page heading (0 h1); cost to change now: 20 minutes.
- BAD — card title links 25px tall (25/48px at 390); cost: 20 minutes.
- BAD — no entry/vote counts or source hyperlink on the cards; cost: half a day
  including API data; NOT LANDED — needs a product call about what counts to show.
- SUGGESTION — chip the `updated …` text, link inline URLs and break the 463-entry
  paragraph into scannable rows; product copy; NOT LANDED.

## Landed change

Render `<h1 class="page-title">Lists</h1>` in the Rust handler outside
`#lists-root`, and add a scoped 44px minimum height to `.list-cards .card h3 a`.
The JS mount, card data, badges, grid and descriptions are unchanged.

Decision recorded: h1 + tap target only. Rejected adding counts or create-list
actions — they need API/product decisions, not a reversible CSS change.

Candidate DOM injected into the live page, before → after:

| width | h1 | title links | cards | grid | main text | overflow |
|---|---|---|---|---|---|---|
| 1440 | 0→1 (`Lists`, 34px) | 25→44px, 25→44px | 2 | `repeat(2, 1fr)` unchanged | 1193→1199 chars | 0 → 0 |
| 390 | 0→1 (`Lists`, 34px) | 25→44px, 48→47px | 2 | single column unchanged | 1193→1199 chars | 0 → 0 |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_lists_index -v
# RED:  3 tests, 1 FAILED and 1 ERROR (h1 and link rule absent; mount guard passed)
# GREEN: Ran 3 tests in 0.008s — OK
```

Build/deploy deliberately not run: Rust/CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: ee0d555 (see the Done entry in `docs/plans/page-review-ledger.md`).
