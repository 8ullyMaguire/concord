# Page review 20 — `/projects/concord/roadmap`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 20.

## Evidence

- Screenshots: `20-roadmap-1440.png`, `20-roadmap-390.png` (before) and
  `20-roadmap-candidate-1440.png`, `20-roadmap-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: Roadmap — Concord` (29 chars);
  h1 `Roadmap · concord`; main 398 chars; 0 milestones; summary `0 features in
  milestones / 0 open / 0 shipped`; empty state `No milestones yet` plus one
  explanatory sentence; document overflow 0. The baseline's `0 milestones in
  milestones` and `List all yays` button are gone.
- Create form controls measured 185x21 (title), 124x24 (date), 138x32 grey
  `rgb(239,239,239)` submit at both widths. 0 `.milestone-card`s.
- Harness pitfall: the review tab was `visibilityState === 'hidden'`, which froze
  the `.btn` CSS transition at `currentTime 0`; colour probes kept reading grey
  until `Page.bringToFront` was called. Colour readings below are from the
  visible tab after the transition settled.

## Verdict: BAD

- GOOD — honest empty state that defines milestones and the backlog, clear
  heading/subtitle, 0 pager noise, no document overflow.
- BAD — three undersized form controls and a grey submit that reads disabled.
  Cost to change now: 20 minutes.
- BAD — the create form is shown to an anonymous visitor even though a write is
  required; no auth gate is passed to the page. Cost: auth-aware rendering;
  NOT LANDED — needs an owner decision about hiding vs explaining the form.
- UGLY — three zero counters before any data exists; cost: half an hour;
  NOT LANDED — cosmetic and reversible but lower priority than controls.
- SUGGESTION — link the empty state to the create form/backlog and drop `·
  concord` from the h1; product copy call; NOT LANDED.

## Landed change

Two scoped CSS rules: `.ms-create input { min-height:44px }` and
`.ms-create button[type=submit] { min-height:44px; background:var(--indigo); color:#fff }`.
The JS, form names, ids, submit handler and empty-state copy are untouched.

Decision recorded: reuse the site's primary colour for the sole create action
rather than adding a new component. Rejected: an auth gate or a link in the
empty state — those change what a visitor can do and need product sign-off.

Candidate DOM injected into the visible live page, before → after:

| width | title input | date input | submit | cards | overflow | main height |
|---|---|---|---|---|---|---|
| 1440 | 21→44px | 24→44px | 32→44px, grey→`rgb(95,98,234)`, text→white | 0 | 0 → 0 | 870px |
| 390 | 21→44px | 24→44px | 32→44px, grey→`rgb(95,98,234)`, text→white | 0 | 0 → 0 | 714→721px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_roadmap -v
# RED:  3 tests, 2 FAILED (both scoped CSS rules absent; hooks guard passed)
# GREEN: Ran 3 tests in 0.771s — OK
```

Build/deploy deliberately not run: CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 5afbcd8 (see the Done entry in `docs/plans/page-review-ledger.md`).
