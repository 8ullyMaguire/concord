# Page review 30 — `/projects/concord/complaints/2380`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 30.

## Evidence

- Screenshots: `30-complaint-detail-1440.png`, `30-complaint-detail-390.png` (before) and
  `30-complaint-detail-candidate-1440.png`, `30-complaint-detail-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: complaint 2380 — Concord` (36 chars);
  main 1,617 chars; `#complaint-root[aria-busy=false]` with exactly one complaint
  `Grouping is not scheduling: I cannot say what blocks what`, `validated` badge,
  impact 7, meter `aria-label="impact 7 out of 20, 35 percent of the maximum"`
  and a 35% fill, `Features answering this (10)` with 10 linked features, Discussion 0;
  0 overflow.
- 2 h1s and 2 identical breadcrumbs: the server `Complaint · concord` explainer
  and the JS complaint title. The visual impression of a "second complaint" is
  the duplicated page-head, not a second record.
- Linked feature titles measured 26px tall at 1440, 26/51px at 390 (wrapped).
- The baseline's "large 7 with green bar cut off" was not re-observed in the DOM
  (meter at y=1121, height 8, track width 300 at 390; document height 3,174px).
  Vision also read the 35% fill as wrong for 7/10; the label states 7 out of 20
  and the arithmetic `severity 3 of 5 × 2 plus 1 report (capped at 10)` is shown,
  so no chart defect is recorded.

## Verdict: GOOD

- GOOD — one complaint, explicit validation status, auditable impact arithmetic,
  labelled meter, all 10 linked features, real discussion count, 0 overflow.
- BAD — linked feature titles 26px (26/51px wrapped at 390). Cost to change now: 15 minutes.
- BAD — two h1s and two breadcrumbs; cost: half a day including shell/JS ownership;
  NOT LANDED — the fix spans every detail page.
- SUGGESTION — collapse the boilerplate page-head into a single heading and put
  the definition behind a help affordance; product call; NOT LANDED.

## Landed change

One scoped CSS rule: `#complaint-root .linked-row a { display:inline-flex;
align-items:center; min-height:44px; }`. No JS, meter label/arithmetic, data or
other pages' links changed.

Decision recorded: fix tap targets only; rejected a global `.linked-row a`
rule because the same class is used outside this page.

Candidate DOM injected into the visible live page, before → after:

| width | first five link heights | link count | meter label | main text | overflow | doc height |
|---|---|---|---|---|---|---|
| 1440 | 26px → 44px (all five) | 10 → 10 | unchanged | 1,617 chars | 0 → 0 | 1,889→2,073px |
| 390 | 26/51/51/26/51 → 44/51/51/44/51px | 10 → 10 | unchanged | 1,617 chars | 0 → 0 | 3,174→3,284px |

Wrapped links stay taller than 44px, which is expected; unwrapped links now meet the target.

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_complaint -v
# RED:  2 tests, 1 FAILED (scoped rule absent; meter guard passed)
# GREEN: Ran 2 tests in 0.011s — OK
```

Build/deploy deliberately not run: CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: b0ef0fb (see the Done entry in `docs/plans/page-review-ledger.md`).
