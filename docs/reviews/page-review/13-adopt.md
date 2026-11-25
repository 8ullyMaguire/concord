# Page review 13 — `/adopt`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 13.

## Evidence

- Screenshots: `13-adopt-1440.png`, `13-adopt-390.png` (before) and
  `13-adopt-candidate-1440.png`, `13-adopt-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 Adopt a project — Concord` (28 chars);
  `h1 Adopt an abandoned project`; main innerText 438 chars; **0 `ul.adoption-list > li`**;
  document overflow 0. The intro states the rule: 90+ days since last commit.
- Empty state before: `Nothing is dormant right now. 23 of 75 projects have a
  measured commit history, and the longest measured silence is 85.5 days.`
  (126 chars). 85.5 is below the stated 90-day rule, so the pool is correctly
  empty; the sentence still reads as a contradiction and leaves the reader to
  do the subtraction.
- The 2026-11-20 finding "body below the intro is empty: no list of the
  adoptable projects" is correct in shape but not a missing render: the query
  returned 0 candidates, and the source explains what was measured instead.
  52 of 75 projects have no measured commit history; that blind spot is stated
  as a count, not hidden.
- Vision passes reported a ~700px dead region at 1440 and ~180px at 390, no
  stat cards and no CTA; those are impressions about hierarchy, not broken data.

## Verdict: BAD

- GOOD — a single-purpose h1, an honest 23/75 coverage count, exact measured
  silence, and no invented candidates.
- BAD — `Nothing is dormant right now.` next to `85.5 days` contradicts the
  page's own 90-day rule unless the reader does the arithmetic. Cost to change now: 20 minutes.
- UGLY — the numbers are buried in the intro paragraph with no visual weight,
  and the empty region has no component or next action. Cost: half a day; NOT LANDED.
- SUGGESTION — show a real empty-state card with "4.5 days short" derived from
  the query, and explain what "unmeasured" means for the other 52 projects;
  design/product call; NOT LANDED.

## Landed change

Rewrite only the empty-state branch to name the rule and the gap:
`No project has crossed the 90-day threshold. 23 of 75 projects have a measured
commit history. The longest measured silence is 85.5 days, below the threshold.`
When no silence was measured at all, the tail reads `unmeasured` rather than a
number. Query, intro, heading, list branch and script unchanged.

Decision recorded: make the existing numbers legible against the existing
threshold instead of adding a stat component; the gap claim is derived only
from `pool.longest_silence` and the stated 90-day rule. Rejected: promoting the
empty state to a new card — a visual redesign without a reversible DOM test.

Candidate DOM injected into the live page, before → after:

| width | h1 | empty-state text | list items | main text | overflow | main height |
|---|---|---|---|---|---|---|
| 1440 | 1 → 1 | 126 → 158 chars, threshold named | 0 | 438→470 chars | 0 → 0 | 870px |
| 390 | 1 → 1 | same | 0 | 438→470 chars | 0 → 0 | 714px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_adopt -v
# RED:  3 tests, 1 FAILED (empty-state contradiction; heading and query guards passed)
# GREEN: Ran 3 tests in 0.022s — OK
```

Build/deploy deliberately not run: Rust changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 6bb3691 (see the Done entry in `docs/plans/page-review-ledger.md`).
