# Page review 26 — `/projects/concord/requests/1`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 26.

## Evidence

- Screenshots: `26-request-detail-1440.png`, `26-request-detail-390.png` (before) and
  `26-request-detail-candidate-1440.png`, `26-request-detail-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: request — Concord` (29 chars);
  main 147 chars (`concord` + 13 tabs + `There is no request at this address.`);
  **0 h1/h2/h3**, **0 links outside nav**, 0 overflow.
- Acceptance command: `curl -s -o /dev/null -w 'HTTP %{http_code}\n' --max-time 10 https://concord.polarisocial.xyz/projects/concord/requests/1` → `HTTP 404`. The missing record is honestly reported, not a 200.
- `requests.js::renderError` draws the sentence as a `<p>`; 404 status, not a crash.
- Vision claimed horizontal overflow at 390px; DOM measured `scrollWidth-clientWidth = 0` at both widths, so the claim is not recorded as a defect.

## Verdict: BAD

- GOOD — genuine 404 with honest copy, project shell and Requests tab intact, 0 overflow.
- BAD — no page heading (0 h1/h2/h3) and no in-app way back (0 links outside nav). Cost to change now: 20 minutes.
- BAD — missing ID not echoed and no explanation of why the address is empty. Cost: half a day including copy/API decision; NOT LANDED.
- UGLY — single sentence floating in dead space (doc height 1294/1605px for 147 chars); cost: half a day including a shell change; NOT LANDED.
- SUGGESTION — reuse the index's icon/heading empty state and distinguish a missing ID from a bad URL; product copy; NOT LANDED.

## Landed change

In `missing_request`, render `<h1 class="page-title">Request not found</h1>` and
a scoped `Back to requests` link outside `#request-root`, so `requests.js`
`replaceChildren` cannot remove them. Add `.missing-request-back` with a 44px
minimum height. The 404 status, JS error copy, project shell and data are unchanged.

Decision recorded: fix the dead end and heading only; rejected replacing the
whole state with the index component because that would change the JS error path
for both index and detail.

Candidate DOM injected into the live page, before → after:

| width | h1 | back link | empty-state y | main text | overflow |
|---|---|---|---|---|---|
| 1440 | 0→1 (`Request not found`, 34px) | 0→1, 44px, `href=/projects/concord/requests` | 228→305px | 147→182 chars | 0 → 0 |
| 390 | 0→1 (`Request not found`, 34px) | 0→1, 44px, same href | 499→576px | 147→182 chars | 0 → 0 |

The first injection omitted the scoped CSS and measured a 40px link; the
re-run with the candidate's CSS measured 44px before committing.

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_request_detail -v
# RED:  3 tests, 1 FAILED and 1 ERROR (title/back link absent; JS guard passed)
# GREEN: Ran 3 tests in 0.435s — OK
curl ... /projects/concord/requests/1 -> HTTP 404 (unchanged)
```

Build/deploy deliberately not run: Rust/CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: d691f11 (see the Done entry in `docs/plans/page-review-ledger.md`).
