# Page review 29 — `/projects/concord/features/5755`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 29.

## Evidence

- Screenshots: `29-feature-detail-1440.png`, `29-feature-detail-390.png` (before) and
  `29-feature-detail-candidate-1440.png`, `29-feature-detail-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: feature 5755 — Concord` (34 chars);
  main 4,312 chars; `#feature-root[aria-busy=false]` with the real record
  `Auto-assign new features to the current milestone`, badges `rejected`
  and `complaint-backed`, score 1500 ±350, impact 5.00, Solutions (0),
  Consensus, Complaints (1), Tags (0), Milestone, Discussion 0; 0 overflow.
- The baseline's stuck `Loading the feature…` / `Loading comments…` states are gone:
  the record and discussion count are real, `aria-busy=false`.
- Two consent warnings remained: `#concord-message` (`cookies must be accepted
  before interacting with this site`) 71px at y=0 and `.cookie-notice` 116px at
  y=71 at 390px; nav pushed to y=188. At 1440 the red bar was 46px at y=0.
- 2 h1s and the breadcrumb appear twice: server `Feature · concord` explainer
  and JS record heading.

## Verdict: BAD

- GOOD — real record, honest badges, uncertainty shown with ±350, populated
  sections, 0 overflow; baseline loading states resolved.
- BAD — duplicate consent bar cost 71px of phone viewport; cost to change now: 20 minutes.
- BAD — two h1s and duplicated breadcrumb; cost: half a day including shell/JS
  ownership; NOT LANDED — changes the page's heading structure beyond one bar.
- BAD — a rejected feature still shows live-looking 1500/5.00 scores; cost: half
  a day including product/data decision; NOT LANDED.
- SUGGESTION — mark the uncertainty band with a fill/marker so it does not read
  as an unfinished progress bar; product visual call; NOT LANDED.

## Landed change

In `consent.js::tell()`, suppress only the courtesy message
`cookies must be accepted before interacting with this site` while a
`.cookie-notice` is visible. The notice already says interactions are off until
accepted. Server enforcement, other courtesy messages (guest limit, generic
errors), page markup and data are unchanged.

Decision recorded: reject a global hide of `.concord-message` — a guest-limit
error must still be shown. Suppress only the duplicated consent sentence.

Candidate DOM injected into the live page, before → after:

| width | red bar | notice y | nav y | page-head y | #feature-root y | h1 | overflow | doc height |
|---|---|---|---|---|---|---|---|---|
| 1440 | 46px at y=0 → gone | 46→0px | 100→54px | 273→228px | 435→389px | 2 → 2 | 0 → 0 | 2,536→2,490px |
| 390 | 71px at y=0 → gone | 71→0px | 188→116px | 570→499px | 783→711px | 2 → 2 | 0 → 0 | 3,777→3,706px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_feature_consent -v
# RED:  2 tests, 1 ERROR (no guard in tell(); enforcement guard passed)
# GREEN: Ran 2 tests in 0.050s — OK
```

Build/deploy deliberately not run: JS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: c9002f8 (see the Done entry in `docs/plans/page-review-ledger.md`).
