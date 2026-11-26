# Page review 36 — `/` with a session

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/signed-in-visual.json`, `/` row.

## Evidence

- Session: user authorized account creation; the saved identifier `polaris`
  returned `409 {"error":"user \"polaris\" exists"}` on registration and
  `401 invalid credentials` on login, so a throwaway account
  `polaris-review-20261126` was registered with the vault-filled password.
  The browser is now signed in (`concord.user` in storage, nav shows the
  account name and `Sign out`). No credential value is recorded here.
- Screenshots: `36-home-signed-in-1440.png`, `36-home-signed-in-390.png`
  (before) and `36-home-signed-in-candidate-1440.png`,
  `36-home-signed-in-candidate-390.png` (injected candidate), in this directory.
- Live DOM at both widths: title `🐴 Projects — Concord` (21 chars), main 4,500
  chars, h1 `The forge for decisions, not just code.`, 11 headings, 9 nav links
  ending in the account name, 0 document overflow. The anonymous marketing hero
  and card sections are unchanged.
- The account link deliberately points to `/projects`: `session.js` documents
  that no account page exists in this build (`ACCOUNT_HREF = '/projects'`).
  That is a product decision, not a broken link.
- Account link measured 107x61px at 1440 (name wrapped) and 120x44px at 390;
  `Sign out` measured 50px at 1440 and 31px at 390. Header height was 70px at
  1440 and 177px at 390, with 0 overflow.

## Verdict: GOOD

- GOOD — signed-in shell works, account and sign-out render, hero/nav/cards
  intact, 0 overflow at both widths.
- BAD — account name wraps at 1440 (61px control, 70px header) and `Sign out`
  is 31px at 390. Cost to change now: 15 minutes.
- BAD — signed-in user still gets the anonymous acquisition hero and duplicate
  CTAs (`Start searching` 42px, `Explore the forge` 38px). Cost: half a day
  of product/dashboard work; NOT LANDED — not a reversible CSS call.
- SUGGESTION — give the account a real destination page once one exists;
  NOT LANDED — product call, documented in `session.js`.

## Landed change

One CSS rule for `.site-nav [data-auth-link], .site-nav .nav-signout`:
`inline-flex`, `align-items:center`, `min-height:44px`, `white-space:nowrap`.
JS (including `ACCOUNT_HREF`), markup, copy, session handling and hero content
are unchanged.

Decision recorded: fix the two nav controls only. Rejected a dashboard redesign
for signed-in home — it needs product ownership, and this row's measurable
defect is the control geometry.

Candidate DOM injected into the visible signed-in page, before → after:

| width | account | Sign out | header height | overflow |
|---|---|---|---|---|
| 1440 | 61px→44px, width 107→120px | 50→44px | 70→53px | 0 → 0 |
| 390 | 44px unchanged | 31→44px | 177px unchanged | 0 → 0 |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_signed_in_nav -v
# RED:  2 tests, 1 FAILED (CSS rule absent; account destination guard passed)
# GREEN: Ran 2 tests in 0.133s — OK
```

Build/deploy deliberately not run: CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: f2f8472 (Done row 36 in `docs/plans/page-review-ledger.md`).
