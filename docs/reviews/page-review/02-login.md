# Page review 02 — `/login` (Sign in)

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 02.

## Evidence

- Screenshots (real browser, both widths): `02-login-1440.png`, `02-login-390.png` in this directory.
- Live DOM before change: title `🐴 Sign in — Concord` (20 chars); no `h1` — the page's only
  own heading is `h2 Sign in` (footer groups are also `h2`); body text 600 / 592 chars;
  document overflow 0 at 1440x1000 and 390x844; nav has 9 links and points a plain,
  unmarked `Sign in` link at the page it is already on.
- Form before change, 1440 → 390: text input 1120x21 → 350x21; submit button 1120x21 →
  350x21; button background `rgb(239,239,239)` with black text — the primary action was
  the weakest-looking control on the page while the cookie banner's button was indigo.
- Premise measured before editing: `crates/web/assets/css/style.css` defines `.auth-page`,
  `.auth-card`, `.auth-title`, `.auth-label`, `.auth-input`, `.auth-hint`, `.auth-submit`,
  but `crates/web/src/misc.rs` emitted none of those classes. Every one of those rules was
  dead. This was a wiring defect, not a missing design.
- Vision pass agreed with the numbers: form stretched across the whole content column,
  button looked disabled, no card, large empty band below the form, redundant nav link.
  The consent notice measured 54px at 1440 and 116px at 390 in these captures.

## Verdict: BAD

- GOOD — zero overflow at both widths, one short title, the deliberate "same message"
  explanation is present, and the existing auth stylesheet already contains the right
  card, spacing, focus ring and hint design. Keep that stylesheet.
- BAD — the shipped auth styles were dead: input 21px tall, submit 21px tall and grey,
  form 1120px wide on a 1440px viewport, no h1. Cost to change now: 30 minutes.
- BAD — `Sign in` nav link has no active state on `/login`; the header still offers a link
  to the page the reader is already on. Site-wide nav-state row, not this page's patch.
- UGLY — 600 chars of body text in a 1000px viewport with no card leaves the bottom two
  thirds empty. Wiring the shipped `.auth-card` fixes the anchoring; vertical centring is
  NOT LANDED because it is a layout call, not a reversible CSS declaration.
- SUGGESTION — add "Forgot password?" and a password-visibility toggle. Cost: a day
  (backend recovery flow), needs an owner decision; NOT LANDED.
- SUGGESTION — compact the 116px phone consent notice. Cost: ~half a day across all
  pages and it gates writes; NOT LANDED here.

## Landed change

Wire the existing auth classes into the `/login` handler only: `.auth-page > .auth-card`,
`h1.auth-title`, `.auth-label`, `.auth-input`, `btn btn-primary auth-submit`, `.auth-hint`,
`.auth-alt`. Add `min-height: 44px` to the existing `.auth-submit` rule (it had padding
but no guaranteed tap target). `/register` keeps its current markup and is filed as its own
row; it has the same dead-style premise.

Decision recorded: adopt the shipped stylesheet rather than authoring a second form style.
Rejected: a new `.login-form` CSS block, which would have left the original dead rules in
place and given the two auth pages two different designs.

Candidate DOM injected into the live page, before → after:

| width | input | submit | card | overflow |
|---|---|---|---|---|
| 1440 | 1120x21 | 1120x21 grey | none | 0 → 0 |
| 390 | 350x21 | 350x21 grey | none | 0 → 0 |
| 1440 with classes | 350x46 | 350x44 indigo on white | 416x419 | 0 |
| 390 with classes | 268x46 | 268x44 indigo on white | 318x423 | 0 |

Gate, run once before the edit (RED) and once after (GREEN):

```
python3 -m unittest tests.unit.test_page_review_login -v
# RED:  2 tests, FAILED (auth-page not found; min-height regex not found)
# GREEN: Ran 2 tests in 0.149s — OK
```

Build/deploy deliberately not run: the Rust handler changed and this host cannot compile
the project (glibc mismatch); the branch is the deliverable and the live site still serves
`065e0a9`. Compile on thinkcentre before any deploy.

Commit: 3c7f24f (see the Done entry in `docs/plans/page-review-ledger.md`).
