# Page review 03 — `/register` (Create an account)

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 03.

## Evidence

- Screenshots: `03-register-1440.png`, `03-register-390.png` in this directory.
- Live DOM before change: title `🐴 Create an account — Concord` (30 chars); no `h1` —
  the page's own heading is `h2 Create an account`; body text 629 / 621 chars; document
  overflow 0 at both widths; three labelled inputs and one submit button all with `class=""`.
- Fields before, 1440 → 390: each input 1120x21 → 350x21; submit 1120x21 → 350x21 with
  background `rgb(239,239,239)`. The auth stylesheet shipped with this project was as
  dead on `/register` as it was on `/login` (measured in row 2).
- Vision pass said the mobile button overlapped the password input. The DOM does not
  confirm an overlap: password bottom y=495, button top y=495 — adjacent edges with a
  zero gap. Recorded as an impression; the measured defect is insufficient spacing,
  which the shipped `.auth-submit { margin-top: 1rem }` resolves when wired.
- Consent notice measured 54px at 1440 and 116px at 390, same as the other auth page.

## Verdict: BAD

- GOOD — zero overflow at both widths, three correctly labelled fields with stable ids,
  and the guest-to-account promise is stated in the page's own copy. Keep that promise.
- BAD — the shipped auth styles were dead: all fields 21px tall, submit 21px grey and
  full-width, no h1, no card. Cost to change now: 30 minutes.
- BAD — the form occupies y≈130–360 of a 1000px viewport, leaving ~615px empty below;
  the auth pair reads as a stub next to the sign-in page. Wiring the shipped card fixes
  anchoring; vertical centring is NOT LANDED (layout call).
- UGLY — no password requirements, confirmation field, terms notice, or "already have
  an account?" link. Cost: a day with a recovery flow; owner decision; NOT LANDED.
- SUGGESTION — move the guest-identity copy above the button so it motivates before the
  action rather than reading like a footnote after it. Cost: 15 minutes; NOT LANDED —
  changing persuaion copy is a product call, not a proved visual defect.

## Landed change

Wire the existing auth classes into the `/register` handler: `.auth-page > .auth-card`,
`h1.auth-title`, `.auth-label`, `.auth-input`, `btn btn-primary auth-submit`, `.auth-hint`.
Field ids, form action and the guest-identity copy are unchanged. The 44px minimum on
`.auth-submit` landed in row 2's CSS and is shared by both pages; no new CSS was added here.

Decision recorded: reuse the same stylesheet as `/login` rather than give registration its
own form style. Rejected: a register-only style block, which would have made the two auth
pages diverge again.

Candidate DOM injected into the live page, before → after:

| width | input | submit | card | overflow |
|---|---|---|---|---|
| 1440 | 1120x21 | 1120x21 grey | none | 0 → 0 |
| 390 | 350x21 | 350x21 grey | none | 0 → 0 |
| 1440 with classes | 350x46 | 350x44 indigo | 416x447 | 0 |
| 390 with classes | 268x46 | 268x44 indigo | 318x450 | 0 |

Headings after injection: `H1:Create an account` followed only by the footer's h2 groups.

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_register -v
# RED:  2 tests, FAILED ('auth-page' not found in register source)
# GREEN: Ran 2 tests in 0.003s — OK
```

Build/deploy deliberately not run: Rust handler changed and this host cannot compile the
project (glibc mismatch); the live site still serves `065e0a9`. Compile on thinkcentre
before any deploy.

Commit: 0078cc2 (see the Done entry in `docs/plans/page-review-ledger.md`).
