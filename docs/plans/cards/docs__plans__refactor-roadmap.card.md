# docs/plans/refactor-roadmap.md — plan card

Source: `docs/plans/refactor-roadmap.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

`docs/reviews/2026-11-15-implementation-critique.md` carries every number and the command behind it.
skeleton's contrast and sticky-tray defects. Spec: `docs/specs/2026-11-26-reforged-ui-port-spec.md`. Plan:
`docs/plans/2026-11-26-reforged-ui-port.md`. Steps 1–9 below remain the code-shape program; this slice does not close them.
| `crates/app/src/lib.rs` | 427 KB, 217 handlers, 179 routes | one file is one review blind spot |
| `crates/domain` | 1 line | the crate graph claims a layout the code lacks |
**Done 2026-11-15.** The critique is `docs/reviews/2026-11-15-implementation-critique.md`, so the argument lives with the
test -f docs/reviews/2026-11-15-implementation-critique.md && grep -c '^###' docs/reviews/2026-11-15-implementation-critique.md
**First task (exact).** Add `crates/app/src/policy.rs`:
handler takes `Authz<Policy>` instead of calling `bearer_user`; `main.rs` asserts at startup that every registered route
python3 tests/e2e/api_surface.py --anonymous        # every non-Public route answers 401/403, not 200
**Done when** `grep -c 'bearer_user' crates/app/src/lib.rs` is 0 and the e2e suite is green.
`crates/app/src/policy.rs` exists, with a different vocabulary than the sketch above and for a measured reason:

## Copy-pasteable code / commands

test -f docs/reviews/2026-11-15-implementation-critique.md && grep -c '^###' docs/reviews/2026-11-15-implementation-critique.md
# 9  (the nine criticisms)

pub enum Actor { Anonymous, User(i64), Guest(i64) }
pub enum Policy {
    Public,                                 // no session needed
    Session,                                // any signed-in user, guests included
    Member(Action),                         // signed in, not a guest, membership checked
    Maintainer(Action),                     // signed in, not a guest, maintainer or better
    Operator,                               // an operator account
}
pub fn policy_for(method: &str, path: &str) -> Option<Policy>   // the table, one line per route

cargo test -p concord-app --lib policy              # the table covers 179/179 registered routes
python3 tests/e2e/api_surface.py --anonymous        # every non-Public route answers 401/403, not 200

## Verification command and expected output

the meta-tests were repaired and measured that the gate runs 8 of the tree's 29 e2e suites.)
* **No behaviour change in steps 1 and 3.** If the gate output changes for a reason other than the named one, the step is
  wrong, not the gate.
| e2e suites the gate runs | 30 of 30 (`RECORDED_UNRUN = 0`) | the suites that could catch a refusal path are the ones nobody runs |
code it argues about. Verify:
test -f docs/reviews/2026-11-15-implementation-critique.md && grep -c '^###' docs/reviews/2026-11-15-implementation-critique.md
answers, and no test fails. The compensating helper (`project_maintainer`) is the right instinct, and it is still only a
**Verification (must fail before, pass after):**
cargo test -p concord-app --lib policy              # the table covers 179/179 registered routes
Expected: `policy: 179 routes, 179 policies, 0 unclassified` and `api_surface: 174 routes walked anonymously, 0 unexpected 200`.
**Landed 2026-11-16 — step 1a: the table, the checker and the gate (this is the half that cannot break the site).**
level of the context helpers this tree uses), prints it, and compares it with the router on every gate run:
route_policies: PASS — every registered route declares who may call it
unrelated work, so the local `make gate` was starved and the same gate was run there instead:
gate: PASS                       # run 43841609784 · github.com/8ullyMaguire/concord/actions/runs/43841609784
route_policies: PASS — every registered route declares who may call it
anonymous_walk: PASS — nothing declared as refused answers a stranger, nothing declared public refuses one
seeds `probe-page-<stamp>`. Not one failure is a `401` or `403`, so the auth gate changed no page. It therefore cannot pass against
the title assertion is `<title>Suki: Documents — Concord</title>`), and `gate.sh`'s smoke layer now runs fixture → `probe_pages`
requirement is structural: **the instance under test must read the database the probe seeds.**

## RED/GREEN evidence

**Done when** `grep -c 'bearer_user' crates/app/src/lib.rs` is 0 and the e2e suite is green.
# before: "suites: 26 · 15 · 8 · 5 · 18 · 15 · 7 · 5 passed"  after: 29 suites, RECORDED_UNRUN 0
| 2 | security baseline (headers, cookie, CSP, rate limit, renderer) | **2a done 2026-11-16 — headers and a CSP that refuses something.** `security_headers` sets CSP, `X-Frame-Options: DENY`, `nosniff`, `Referrer-Policy`, HSTS on every response, with `script-src 'self'` and **no `'unsafe-inline'`** (the live instance sent `script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'`, a policy that refuses nothing). The inline scripts that made that possible are gone: seven dead placeholder passes and the archive control (now `assets/js/project-archive.js`, tag still emitted only for a maintainer), plus the load-bearing `onsubmit="return false;"` on the milestone form, replaced by `preventDefault()`. Instrument: `scripts/parity/probe_security_headers.py` — **10 problems on live before, PASS on live after deployment** ("deployed `a396746` by hand: `install -m 755 target/release/concord-cli ~/concord-deploy/concord-rs.new && systemctl --user restart`, because `make deploy`'s `scp` to its own host failed with `Connection closed` — since fixed by the other session in `a396746`"); browser proof: `milestones_e2e` 5 passed, `board_e2e` 8 passed, `documents_e2e` 6 passed. The live response carried **two** CSP headers — the app's strict one and nginx's estate-wide `estate-security-headers.conf` (`script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'`), appended rather than replaced — so the probe evaluated the *intersection* a browser enforces and printed `[2 policies; 1 permissive]`. **Fixed 2026-11-16, and it was concord's to fix, not the estate's:** declaring any `add_header` in a location cancels nginx's inherited set, so `footer-concord`'s `location /` and the `/api/` snippet generated by `estate/scripts/install-api-404-edge.sh` now declare only the estate's version headers and leave the security five to the app. Measured after: `csp=1 xfo=1 nosniff=1` on `/`, `/projects`, `/api/v1/version` and an unrouted `/api/` path. `probe_security_headers.py` printed `PASS` — after one probe bug was fixed: it compared `"none"` against a token set that keeps its quotes, so it FAILED on `frame-ancestors 'none'` (the strictest value) and passed on `'self'`. Browser proof on the live site under the single strict policy: `/projects/suki/board` rendered **329 of 329** `[data-feature-id]` cards with **zero** `securitypolicyviolation` events and `window.ConcordApi` defined. The estate snippet keeps `'unsafe-inline'` for the sites that still need it; that audit is estate-wide and stays where it was. ADR 0016. **2b done 2026-11-17:** session cookie is the credential and `HttpOnly; SameSite=Lax`; rate limiting uses `polaris_ratelimit` with a separate login bucket; the `el(tag, props, children)` renderer has **0 non-allowlisted HTML sinks** in `crates/web/assets/js` (only the allowlisted Markdown sink remains). Live `4fce32c`, gate `sinks 1 · allowlisted 1`, CI `44059916800`. |
| 1 | authorization as a table + audit + gate | **done at `1de65dd` (row 1b re-proof).** After the D-10 method-aware revert and all step-3 module moves: `cargo test -p concord-app --lib policy` 7 passed; 0 failed; `route_policies: PASS — every registered route declares who may call it`, 203 registered / 203 declared / 0 missing. Live `/version` equality True (`concord-rs 0.0.0+1de65dd+vendor`); `anonymous_walk: 0 unreachable · 0 hole(s) · 0 declared but not enforced · PASS`; `probe_security_headers: PASS`. The gate and the live walk agree: no declared private route answers a stranger, no public route refuses one. |
| 2 | security baseline (cookie, CSP, rate limit, renderer) | **2a done 2026-11-16; 2b done 2026-11-17.** Headers + a strict CSP live and browser-proven (see Claims, row 2). Cookie: `login` always set `concord_nav` as `HttpOnly; SameSite=Lax` and nothing read it — `presented_token` now falls back to it (`df6f881`), proved by `no credential 401 · cookie only 200 · header only 200` and `Path=/; HttpOnly; SameSite=Lax[; Secure]`. Rate limiting is wired through the vendored `polaris_ratelimit` (class from the matched route, client from `client_key`, 429 + `Retry-After`, `X-RateLimit-*` on every response); `probe_rate_limit.py --budget 3` → `login #1..#3 422, #4 429 retry-after=19s limit=3`, `second client 422 (own bucket)`, `api read 200 (separate budget)`, **PASS**. **2b page half landed 2026-11-16 (this commit):** `session.js` no longer reads or writes `concord.token`; a stale token is deleted on load, `signedIn()` trusts the user record after a reload, `authHeaders()` sends nothing, and sign-out always reaches the server. The dead `token()` helpers in `rank.js`/`scout.js` are gone. `presented_token` ignores an empty `Bearer ` so it cannot shadow the cookie. Four `credential_tests` (`cargo test -p concord-app --lib` → `15 passed; 0 failed`) and `scripts/parity/check_session_storage.js`, wired into the gate's frontend arm, guard it; both were seen red when their fix was removed. **2b renderer first slice landed 2026-11-17 (D-11):** `dom.js` exports `el(tag, props, children)` with text nodes and
  browser and is wired into `make gate`. RED proof: mutating `el()` to write `innerHTML` failed with `el() did not create
  exactly one text child`; restoring passed. `innerHTML` occurrences in assets: 137→136. **Live (`4c05881`):** `/version` equality True; the served `/assets/js/dom.js` + `/assets/js/notifications.js` pass
  hostile API error, RED-mutation proven (`list.js wrote to an HTML string sink: ["<p>mutant</p>"]`) and restored GREEN.
  with hostile criterion names, feature titles, ids, descriptions, profile names and a hostile load error; RED mutation
  (`root.innerHTML = '<p>mutant</p>'`) reddened it with `a string sink was used`, restore → PASS. Per D-13 the gate now
  RED mutation (restoring `indexListEl.innerHTML = ''`) reddened it with `consensus.js wrote to an HTML string sink: [""]`,
  and a hostile error; RED mutation (`root.innerHTML = '<p>mutant</p>'`) reddened it, restore → PASS. Census 119→115.
