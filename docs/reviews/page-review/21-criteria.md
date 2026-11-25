# Page review 21 — `/projects/concord/criteria`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 21.

## Evidence

- Screenshots: `21-criteria-1440.png`, `21-criteria-390.png` (first paint),
  `21-criteria-settled-1440.png`, `21-criteria-settled-390.png` (after consent),
  `21-criteria-accepted-1440.png`, and `21-criteria-candidate-{1440,390}.png`
  (injected candidate), all in this directory.
- Before consent the page showed the honest but confusing refusal
  `The ranking could not be built: cookies must be accepted before interacting
  with this site — your role in this project is not enough for this change.`;
  `aria-busy` stayed `true`. After accepting consent and reloading, the same
  route settled to `aria-busy=false`, 2005 chars of main text and no notice.
- Settled DOM at both widths: title `🐴 concord: Criteria — Concord` (30 chars);
  headings `h1 concord`, `h2 Criteria`, `h2 Ranking`, `h3 Saved weightings`,
  `h2 Criteria`, `h3 Add a criterion`; 12 form controls with distinct heights
  `[13, 19, 21, 32]` px and 12/12 under 44px; two `.crit-check` rows 22px tall;
  document overflow 0. The baseline's 241px overflow and run-together sub-nav
  are fixed; the bare h1 is not.
- Vision reports a clipped right nav and a logo/COMMUNITY overlap, but the same
  DOM reading gives overflow 0 at both widths; those impressions are recorded
  as impressions, not as measured defects.

## Verdict: BAD

- GOOD — honest empty state (`This project has no criteria.` then `No criteria
  yet`), clear explanation of criterion direction, real add/save/rank forms.
- BAD — 12 controls under 44px (13/19/21/32px) at both widths. Cost: 20 minutes.
- BAD — `Saved weightings` says values are stored from "the boxes above" while
  no weight boxes render with zero criteria; `Rank with these weights` is a
  primary CTA that cannot work. Cost: half a day including an empty-state
  branch; NOT LANDED — changes what a visitor sees and needs an owner decision.
- UGLY — `Criteria` appears as tab, h2 and a second h2; the empty state points
  to a form roughly 700px below. Cost: a day including reordering; NOT LANDED.
- SUGGESTION — retitle h1 to `Criteria · concord` (shared project shell, affects
  every project page), fix the `risk`/`higher is better` example, and drop the
  duplicate in-page nav; all need product sign-off; NOT LANDED.

## Landed change

Seven scoped CSS rules under `#criteria-root` giving the save/create text
fields, the create select and all three action buttons a 44px minimum height,
and making each `.crit-check` row a 44px inline-flex. No JS, form fields,
labels, ordering or empty-state copy changed.

Decision recorded: fix only the measured tap targets. Rejected: hiding the
Ranking and Saved weightings blocks in the empty state — that changes what the
page shows and needs a product decision, so it is filed above.

Candidate DOM injected into the visible live page, before → after:

| width | control heights | controls under 44px | `.crit-check` rows | overflow | doc height |
|---|---|---|---|---|---|
| 1440 | `[13,19,21,32]` → `[13,44]` | 12 → 2 (checkbox inputs inside 44px rows) | 22→44px | 0 → 0 | 1449→1541px |
| 390 | `[13,19,21,32]` → `[13,44]` | 12 → 2 (same) | 22→44px | 0 → 0 | 2544→2710px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_criteria -v
# RED:  3 tests, 2 FAILED (all seven scoped CSS rules absent; JS hooks guard passed)
# GREEN: Ran 3 tests in 0.037s — OK
```

Build/deploy deliberately not run: CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: d45aca5 (see the Done entry in `docs/plans/page-review-ledger.md`).
