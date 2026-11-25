# Page review 22 — `/projects/concord/consensus`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 22.

## Evidence

- Screenshots: `22-consensus-1440.png`, `22-consensus-390.png`, all in this directory.
- Live DOM at both widths: title `🐴 concord: consensus — Concord` (31 chars);
  `h1 Consensus · concord`; breadcrumb `Projects / concord / Consensus`;
  main text 542 chars; `aria-busy="false"` on `#consensus-root`; document
  overflow 0; footer present.
- The baseline failure is gone: no `Could not load this project's calls. the
  calls index returned no list.` and no retry button. The page now renders a
  stable empty state: `Calls in this project` / `No consensus call has been
  opened in this project yet. A call is opened from a feature's solution arena
  — open a feature from the project page to see whether one is ready.`
- Seven further headings exist in the DOM (`Objections`, `Close this call`,
  `Override window`, `If this call stalls or is blocked`, `Record the decision`
  and one empty `h2`), but each has `ancestorHidden: true` and a 0px rect, so
  they are template branches for a loaded call, not visible defects.
- The only two visible links outside nav are inline prose links (`Projects`,
  `project page`) at 22px; WCAG 2.5.8 exempts inline prose links, so no tap-target
  change is owed.

## Verdict: GOOD

- GOOD — best breadcrumb depth on the site, honest reservation-vs-opposition
  explainer, stable empty state with a concrete next step, zero overflow.
- GOOD — the baseline load error and bare retry were fixed since 2026-11-20.
- UGLY — the empty state is prose-only and its inline link is easy to miss;
  cost: half a day including a real "Open a feature" CTA; NOT LANDED.
- SUGGESTION — link the middle breadcrumb `concord` to the project overview,
  and reconcile the site-wide logo/COMMUNITY overlap the eye pass reported
  (the already-landed row 1 phone rule hides that label at ≤720px, but the
  live build predates it); both need a product/owner decision; NOT LANDED.

## No code change

Nothing on this page met the bar for a reversible change with a measurable
before/after: the baseline defects are fixed and the remaining items are
product copy or site-wide shell work. No targeted test was written because no
code changed; the gate for this row is the screenshot plus the DOM readings
above, not an invented test line.

Build/deploy deliberately not run: nothing changed, and no deploy is allowed on
this branch. Live site still serves `065e0a9`.

Commit: 7ae917b (see the Done entry in `docs/plans/page-review-ledger.md`).
