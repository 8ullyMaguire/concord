# Page review 11 — `/stats`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 11.

## Evidence

- Screenshots: `11-stats-1440.png`, `11-stats-390.png` (before) and
  `11-stats-candidate-1440.png`, `11-stats-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 Statistics — Concord` (23 chars); main innerText
  1913 chars; **11 tables** (status 8 rows, effort 4, complaint status 3,
  language 10, tag 25, license 3, model 2, visibility 1, member role 3,
  document kind 6, arena type 1); document overflow 0; **0 snake_case labels**
  (`in_progress` renders `In progress`) — the 2026-11-20 label finding is fixed.
- All four JS sections were populated (`aria-busy=false`): summary 1216 chars,
  latency 147, responsiveness 216, rising 182. Latency prints `—` with
  `n=0 · unfinished=16 · unmeasured=380` instead of a fake median.
- The page opened with a bare h1 at y=139/325 and **0 eyebrows and 0 ledes**;
  the first table began at y=241/427. At 390px the first table measured 376px
  inside a `.table-scroll` of 300px with `overflow-x:auto`: the data is
  scrollable, but there was no on-page hint that it scrolls.
- Vision passes claimed an unscrollable clipped column; the DOM contradicts it
  (`overflow-x:auto`, scrollW 376, clientW 300). Recorded as an impression,
  not a defect, and not "fixed" by widening the table.

## Verdict: BAD

- GOOD — the status/effort split tells a real story, all four live sections load,
  unmeasured values render as em dashes with their `n`, and there is no overflow.
- BAD — no orientation copy: 0 eyebrow/0 lede before a 1216-char table. Cost to change now: 20 minutes.
- BAD — no totals, no data window and no KPI strip; the 5919 total must be summed by the reader. Cost: a day including API support; NOT LANDED.
- UGLY — alphabetical status order (`Consensus` first, `Draft` third) and effort
  order `L, M, S, XL` instead of lifecycle/magnitude order. Cost: half a day;
  NOT LANDED — the API owns ordering and `stats.js` deliberately does not re-sort.
- SUGGESTION — add "as of" freshness from a real import timestamp and a totals
  row from the summary API; product/data call; NOT LANDED.

## Landed change

Wrap the h1 in the same `.page-head` used by Search and Taxonomy, with eyebrow
`Measure` and a 141-char lede: "One census of the projects you may see. Organic,
seeded and unknown are the provenance split behind every total; wide tables
scroll sideways." No API, JS, table data or ordering was changed.

Decision recorded: state the scroll affordance in copy rather than adding a CSS
gradient or hiding columns — the container already scrolls, and hiding data
would remove the provenance split the page exists to show.

Candidate DOM injected into the live page, before → after:

| width | eyebrows | lede | h1 y | first table y | tables | main text | main height | overflow |
|---|---|---|---|---|---|---|---|---|
| 1440 | 0 → 1 | none → 141 chars | 139→164px | 241→370px | 11 | 1913→2065 chars | 5694→5823px | 0 → 0 |
| 390 | 0 → 1 | none → 141 chars | 325→350px | 427→607px | 11 | 1913→2065 chars | 5954→6135px | 0 → 0 |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_stats -v
# RED:  4 tests, 3 FAILED (eyebrow, provenance lede and scroll hint absent; mount guard passed)
# GREEN: Ran 4 tests in 0.006s — OK
```

Build/deploy deliberately not run: Rust changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 15a92a6 (see the Done entry in `docs/plans/page-review-ledger.md`).
