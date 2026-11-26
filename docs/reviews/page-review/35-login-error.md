# Unscheduled fix — sign-in refused silently (`/login`, `/register`)

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.

## Evidence

- `browser_vault list` found two Concord logins, both identifier `polaris`;
  `browser_vault fill` filled the password. The shipped `auth.js` posts JSON to
  `/api/v1/auth/login`, and the response measured live was
  `401 {"code":"unauthenticated","error":"invalid credentials"}`.
- Before the fix, `document.getElementById('auth-error')` was `null` and the
  page showed no error at all — the click appeared to do nothing. This is the
  user-visible symptom, reproduced in a real browser, not a guess.
- Root cause: `auth.js::showError()` writes to `#auth-error` and returns early
  when that node is absent; `crates/web/src/misc.rs` rendered both auth forms
  without that node. `.auth-error` styling already existed in the stylesheet.
- Screenshots: `35-login-error-candidate-1440.png`,
  `35-login-error-candidate-390.png` (injected candidate, visible error), in this directory.

## Verdict: BAD

- BAD — a refused sign-in produced no message. Cost to change now: 15 minutes.
- GOOD — the request itself was correctly JSON, the server answer was correct,
  and the intended copy `Wrong username or password.` already existed in JS.
- Separate blocker (not a rendering defect): both saved vault logins are
  rejected by the live API, so no signed-in review can proceed. Recorded in the
  ledger Blocked table with the owner and exact unblock.

## Landed change

One hidden `<p id="auth-error" class="auth-error" role="alert">` per auth form,
rendered after the submit button in both `login_form()` and `register()`. No JS,
CSS, API, credential or copy changes. `Html::open(...).close("p")` is used
rather than `void`, because `p` is not a void element.

Decision recorded: fix the missing message target rather than change the 401
handling. Rejected rewriting the form as a native POST — the API deliberately
accepts JSON only, and `auth.js` already implements the correct flow.

Candidate DOM injected into the visible live login page, before → after:

| width | `#auth-error` node | message | height | document overflow |
|---|---|---|---|---|
| 1440 | absent → present | none → `Wrong username or password.` | 0→44px | 0 → 0 |
| 390 | absent → present | none → `Wrong username or password.` | 0→44px | 0 → 0 |

The underlying login still returns 401 with the saved credentials; the fix only
makes that refusal legible.

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_auth_error -v
# RED:  2 tests, 1 FAILED (no #auth-error node in either form)
# GREEN: Ran 2 tests in 0.037s — OK
```

Build/deploy deliberately not run: Rust changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy; the injected candidate above is the measured
proof, not a live deployment.

Commit: db1e838 (extra Done row in `docs/plans/page-review-ledger.md`).
