# Page review 33 — `/projects/concord/settings`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 33.

## Evidence

- Screenshots: `33-settings-1440.png`, `33-settings-390.png` (before) and
  `33-settings-candidate-1440.png`, `33-settings-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: Settings — Concord` (30 chars);
  main 7,740 chars; h1 `Settings · concord`, 14 section headings, 35 labels,
  34 visible charter inputs; 0 document overflow.
- Baseline "Save not visible" is fixed: sticky bar with `All changes saved`,
  `Reset` and `Save charter` at y=957 (1440) / y=804 (390), inside the first
  viewport. `settings.js` still reads the charter from the API and keeps the
  dirty indicator.
- Help text exists for Glicko Tau, Lam and Mu, but 18 of 21 charter labels have
  no visible help text (e.g. Consent Ratio, Override Ratio, the merge quorum trio).
- Controls measured 31 inputs at 41px and 3 at 39px; eight buttons at 32/34px.
- Vision claimed the save bar was clipped and the form missing; DOM shows the
  form and a sticky bar whose button is at y=804 with 32px height at scroll top
  (bottom 836 < 844), so no first-paint clipping is recorded. After the 44px
  change the button bottom is 847, 3px past the fold; the bar is reachable by
  scrolling and no content is hidden.

## Verdict: GOOD

- GOOD — clean labelled form with current values, intro, API-driven charter,
  sticky Reset/Save with dirty state, 0 overflow; baseline Save visibility fixed.
- BAD — fields 39/41px and buttons 32/34px. Cost to change now: 20 minutes.
- BAD — 18 of 21 charter labels have no help text; cost: half a day of domain
  copy; NOT LANDED — writing thresholds by guess would be worse than omission.
- BAD — grouping still alphabetical/`Other`; cost: half a day including a
  product grouping decision; NOT LANDED.
- SUGGESTION — make `Merge Requires Quorum` a boolean control and add units to
  ratio fields; product call; NOT LANDED.

## Landed change

Two scoped CSS rules under `#settings-root`: inputs/selects/textareas and
`.btn` get a 44px minimum height. JS, `FIELD_HELP`, charter values, sticky
position, data and dirty indicator are unchanged.

Decision recorded: fix tap targets only; rejected inventing help copy for 18
decision-critical fields — those values need an owner's definitions.

Candidate DOM injected into the visible live page, before → after:

| width | fields | buttons | Save y | main text | overflow | doc height |
|---|---|---|---|---|---|---|
| 1440 | 39×3 / 41×31 → 44×34 | 32×7 / 34×1 → 44×8 | 957→946px | 7,740 chars | 0 → 0 | 4,931→5,094px |
| 390 | 39×3 / 41×31 → 44×34 | 32×7 / 34×1 → 44×8 | 804→803px | 7,740 chars | 0 → 0 | 7,488→7,690px |

One hidden input/button in each count stays 0px (not rendered).

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_settings -v
# RED:  3 tests, 2 FAILED (CSS rules absent; JS guard passed)
# GREEN: Ran 3 tests in 0.019s — OK
```

Build/deploy deliberately not run: CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: efed185 (see the Done entry in `docs/plans/page-review-ledger.md`).
