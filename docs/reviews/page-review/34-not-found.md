# Page review 34 — `/this-route-does-not-exist`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 34.

## Evidence

- Screenshots: `34-404-1440.png`, `34-404-390.png` (before) and
  `34-404-candidate-1440.png`, `34-404-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 Not found — Concord` (22 chars), main 61
  chars, h1 `Not found`, paragraph `There is no project at this address.`, 9
  nav links at 44px, 1 in-body `All projects` link at 22px, 0 document overflow,
  regular site shell (logo, nav, consent banner, footer).
- Acceptance command: `curl -s -o /dev/null -w 'deliberate 404 HTTP %{http_code}\n' --max-time 10 https://concord.polarisocial.xyz/this-route-does-not-exist` → `deliberate 404 HTTP 404`.
- The baseline raw-monospace-JSON 404 is fixed in the live build: the page now
  renders in the normal shell with heading, sentence and a route back.
- Vision flagged the project-specific sentence as inaccurate for an arbitrary
  route, but `scripts/parity/probe_pages.py:188` and `docs/QUESTIONS.md:36`
  show it is deliberate privacy wording for a private/protected project. It
  stays; changing it is a product/privacy decision, not a rendering fix.
- Vision also flagged the mobile avatar overlapping `COMMUNITY`; that is a
  shared header issue already logged at row 1 and is not fixed from this page.

## Verdict: GOOD

- GOOD — branded 404 in the normal shell, h1, plain sentence, working nav,
  correct 404 status, 0 overflow at both widths.
- BAD — one in-body recovery link at 22px. Cost to change now: 20 minutes.
- BAD — copy says "project" for an arbitrary bad route; cost: product/privacy
  decision plus a parity-script update; NOT LANDED — deliberate wording.
- SUGGESTION — expose the debug JSON in `<details>` and consider a
  back-to-previous action; NOT LANDED — product call.

## Landed change

`not_found()` in `crates/web/src/lib.rs` now wraps the existing message in the
already-defined `.notfound` / `.notfound-links` classes and adds a `Search`
action next to `All projects`. One CSS rule gives both links 44px targets.
The sentence, 404 status, page title, nav and API are unchanged.

Decision recorded: keep the project-specific sentence. Rejected generic copy —
it would weaken the private-project 404 signal and break the parity check.

Candidate DOM injected into the visible live page, before → after:

| width | in-body links | link heights | main text | nav | overflow | doc height |
|---|---|---|---|---|---|---|
| 1440 | 1→2 | 22→44px, Search 44px, `/projects` + `/search` | 61→68 chars | 9 | 0 → 0 | 1,294px |
| 390 | 1→2 | 22→44px, Search 44px, same hrefs | 61→68 chars | 9 | 0 → 0 | 1,605px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_not_found -v
# RED:  2 tests, 2 FAILED (link row and CSS absent)
# GREEN: Ran 2 tests in 15.478s — OK
curl .../this-route-does-not-exist -> deliberate 404 HTTP 404
```

Build/deploy deliberately not run: Rust/CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy; the candidate DOM above is the measured proof,
not a live deployment.

Commit: 49c028f (see the Done entry in `docs/plans/page-review-ledger.md`).
