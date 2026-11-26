# Page review 32 — `/projects/concord/audit`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 32.

## Evidence

- Screenshots: `32-audit-1440.png`, `32-audit-390.png` (before) and
  `32-audit-candidate-1440.png`, `32-audit-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: audit log — Concord` (31 chars);
  main 5,829 chars; h1 `Audit log · concord` with a real explainer; filter bar
  `Kind` / `Action` / search / `Apply`; summary `Showing 50 of 898 entries —
  the filter excluded 848.` (50+848=898); 50 table rows with WHEN/ACTION/WHO/ENTITY;
  0 pager controls; 0 document overflow.
- Filter controls measured 19px selects, 21px search input, 32px Apply at both widths.
- The 545px-wide table sits in `.table-scroll` with `overflow-x:auto`
  (scrollWidth 545 / clientWidth 350 at 390px), so it is reachable; no page overflow.
- Consecutive rows with the same reason have different timestamps (10:40:27 and
  10:40:20) and the duplicate-warning scores differ (0.859 / 0.781), so the
  visual duplicates are distinct events, not a rendering bug.
- Vision claimed the filter bar caused page-wide overflow; DOM measured 0, so
  the claim is not recorded as a defect.

## Verdict: GOOD

- GOOD — honest arithmetic summary, labelled columns, filter bar, reachable
  wide table, no duplicate-rendering defect, 0 overflow.
- BAD — filter controls 19/19/21/32px. Cost to change now: 15 minutes.
- BAD — no pager: 50 of 898 shown, 0 next/prev controls in the DOM. Cost: half
  a day including API cursor work; NOT LANDED — API/product call.
- BAD — ENTITY shows only a type (`feature`), not an id; cost: half a day
  including link targets; NOT LANDED — product call.
- SUGGESTION — add a phone scroll hint for `.table-scroll` as row 19 did for
  ranking, and add a clear-filter action; NOT LANDED — copy/ownership calls.

## Landed change

Three scoped CSS rules under `#audit-root .audit-controls` giving both selects,
the search input and the Apply button 44px minimum height. JS, filters, count
arithmetic, rows and table scroll are unchanged.

Decision recorded: fix tap targets only. Rejected restyling the filter bar into
a stacked layout — DOM showed no overflow; that would be a visual redesign, not
a measured fix.

Candidate DOM injected into the visible live page, before → after:

| width | selects | search | Apply | rows | summary | table scroll | overflow |
|---|---|---|---|---|---|---|---|
| 1440 | 19→44px | 21→44px | 32→44px | 50 | unchanged | 1120/1120 | 0 → 0 |
| 390 | 19→44px | 21→44px | 32→44px | 50 | unchanged | 545/350 auto | 0 → 0 |

Document height changed 4,324→4,336px (1440) and 5,906→5,937px (390).

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_audit -v
# RED:  2 tests, 1 FAILED (CSS rules absent; filter/count guard passed)
# GREEN: Ran 2 tests in 0.057s — OK
```

Build/deploy deliberately not run: CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: ac5bca3 (see the Done entry in `docs/plans/page-review-ledger.md`).
