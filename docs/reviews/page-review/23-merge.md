# Page review 23 — `/projects/concord/merge`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 23.

## Evidence

- Screenshots: `23-merge-1440.png`, `23-merge-390.png` (before) and
  `23-merge-candidate-1440.png`, `23-merge-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: Merge requests — Concord`
  (36 chars); h2 `Merge requests` and h2 `Open a merge request`; main 2810 chars;
  empty state `No merge request has been opened here yet. A change has to pass
  consensus before this is the question — but this is the last step, and nothing
  lands without it.`; §5.7 explainer.
- Baseline prefilled title is fixed: `#merge-title` has value `""` and
  placeholder `what lands, in one line`. The feature select is still preselected
  to `5755` (`Auto-assign new features to the current milestone`).
- Phone overflow measured **87px** (`scrollWidth-clientWidth`). Cause found in
  the DOM: `#merge-create-form.form-grid` has `grid-template-columns: 453px`
  inside a 350px form because the longest `<option>` sets the `1fr` track's
  min-content width; select width 453px. Desktop had no overflow (552px+552px).
- Controls measured 19px (select at 390), 21px (title), 26px (select at 1440)
  and 32px (submit).

## Verdict: BAD

- GOOD — clear status statement, workflow placement, §5.7 citation, focused
  two-field form, and the prefilled-title defect is gone.
- BAD — 87px document overflow at 390px. Cost to change now: 20 minutes.
- BAD — all three controls under 44px (19/21/32px). Cost: 20 minutes.
- BAD — feature is preselected, so a junk merge request is still one click away;
  the baseline's contradictory-default finding is only half fixed. Cost: half a
  day including a placeholder option and explicit validation; NOT LANDED —
  changes what a user can submit and needs an owner decision.
- SUGGESTION — link §5.7 to the rule and add a direct anchor from the empty
  state to the form; product copy; NOT LANDED.

## Landed change

Four scoped CSS rules: the phone-only `#merge-create-form` track becomes
`minmax(0, 1fr)`, and the form's select/input/button get `min-width:0` plus a
44px minimum height. The desktop two-column track is deliberately preserved —
an earlier candidate with an unscoped track rule widened the 1440px form from
552px+552px to 1120px and was corrected before committing. No JS, options,
form ids, names or submit handler changed.

Candidate DOM injected into the visible live page, before → after:

| width | grid track | select/input/button | overflow | main text | doc height |
|---|---|---|---|---|---|
| 1440 | `552px 552px` → unchanged | 26/26/32→44/44/44px | 0 → 0 | 2810 chars | 1240px |
| 390 | `453px` → `350px` | 19/21/32→44/44/44px | 87→0px | 2810 chars | 1490→1550px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_merge -v
# RED:  3 tests, 2 FAILED (scoped track and 44px rules absent; JS hooks guard passed)
# GREEN: Ran 3 tests in 0.048s — OK
```

Build/deploy deliberately not run: CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 3b70fe3 (see the Done entry in `docs/plans/page-review-ledger.md`).
