# Page review 37 — `/notifications` with a session

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/signed-in-visual.json`, `/notifications` row (text_len 298).

## Evidence

- Session: a throwaway account was registered with the vault-filled password
  after the saved identifier `polaris` returned `409` on register and `401` on
  login. No credential value is recorded here. The nav renders
  `Polaris Review 2` on this page at both widths, so the client-side session
  is present (the nav is painted from the client-side session).
- Screenshots: `37-notifications-signed-in-1440.png`,
  `37-notifications-signed-in-390.png` (first probe) and
  `37-notifications-session-1440.png`, `37-notifications-session-390.png`
  (confirmed session), in this directory.
- Live DOM at both widths, with the signed-in nav: title
  `🐴 Notifications — Concord` (26 chars), main 61 chars, 0 h1/h2/h3, body
  `Notifications are delivered to the signed-in reader.` + bare `Sign in`
  link at 22px, 0 document overflow.
- The repo's `crates/web/src/misc.rs::notifications()` already renders the
  fixed anonymous state (h1 `Notifications`, 298-char explanation of the two
  permitted notice kinds, 44px Sign in button) from page-review row 4 / commit
  `6c550cb`. The live build predates it.
- CDP cookie listing on the live origin had no `concord_nav` cookie after
  registration; the signed-in nav is painted from the localStorage token, while
  the server-rendered body decides privacy from the cookie. That is why a
  signed-in header can sit above an anonymous inbox on this build.

## Verdict: BAD

- BAD — a signed-in reader still sees the anonymous gate: 61 chars, 0 headings,
  no inbox. Cost to fix: already fixed in source on this branch; unblock is a
  deploy, not new code.
- GOOD — nav session state survives navigation; 0 overflow at both widths;
  the private-inbox rule itself is respected (no leaked notices).
- BAD — bare `Sign in` link 22px; the source fix already makes it a 44px button.
- SUGGESTION — for a reader with a localStorage token but no cookie, consider
  hydrating the inbox client-side; needs API/session ownership; NOT LANDED.

## Landed change

None for this row. The fix is already on the branch (`6c550cb`, row 4), and
re-landing it would be a duplicate. Exact unblock for the live page: deploy a
concord build containing `6c550cb` (or the current `misc.rs::notifications()`),
then re-review; owner is the concord deploy owner. This branch cannot deploy.

Acceptance command and gate from the existing row-4 guard:

```
python3 -m unittest tests.unit.test_page_review_notifications -v
# Ran 4 tests in 0.264s — OK
```

That gate proves the source fix exists; it does NOT prove the live page is
fixed. The live DOM above is the measured evidence of the gap.

Build/deploy deliberately not run: no code changed here, and the live site
still serves `065e0a9`. Compile on thinkcentre before any deploy.

Commit: d91decd (Done row 37 in `docs/plans/page-review-ledger.md`).
