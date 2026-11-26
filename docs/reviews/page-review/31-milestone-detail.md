# Page review 31 — `/projects/concord/milestones/1`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 31.

## Evidence

- Screenshots: `31-milestone-detail-1440.png`, `31-milestone-detail-390.png` (before) and
  `31-milestone-detail-candidate-1440.png`, `31-milestone-detail-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: milestone — Concord` (31 chars);
  main 204 chars; h1 `Milestone` with the subtitle `Its features, grouped by status.`;
  `#milestone[aria-busy=false]` with `Could not load this milestone` /
  `No such API route.`; 0 links outside nav; 0 overflow.
- The baseline's stuck `Loading milestones…` is fixed: the mount settles and
  names the failure. It is not, however, a working page.
- Acceptance command: `curl -s -o /dev/null -w 'HTTP %{http_code}\n' --max-time 10 https://concord.polarisocial.xyz/api/v1/projects/concord/milestones/1` → `HTTP 404`; body `{"error":{"code":"not_found","message":"No such API route."}}`.
  The repo source registers `get_milestone` at
  `/api/v1/projects/{project_id}/milestones/{milestone}` in
  `crates/app/src/api/milestones.rs`, but the live build predates it. This is a
  build/deploy gap, not a wrong JS path — changing the JS to a live-only URL
  would break once the current source is deployed.

## Verdict: BAD

- BAD — no milestone data at all: the only body copy is a raw routing error.
  Cost to fix: deploy the API route; NOT LANDED — deploy owner required.
- BAD — the error state is a dead end (0 recovery links). Cost to change now: 20 minutes.
- GOOD — shell, breadcrumb-equivalent tabs, h1 and subtitle are correct; error
  settles instead of hanging; 0 overflow at both widths.
- SUGGESTION — rename the page title from generic `Milestone` once data loads;
  product call; NOT LANDED.

## Landed change

A helper `errorWithRoadmap(slug, title, message)` in `milestones.js` appends a
`Back to the roadmap` link to both milestone error paths (API failure and the
8-second no-such-milestone fallback), plus a scoped 44px target rule. No API
call, data, mount ids or roadmap page changed.

Decision recorded: fix recovery, not the missing API. Rejected rewriting the
fetch to a slug URL that only works on the stale live build — that would be a
change that breaks on deploy.

Exact unblock for the data fix: deploy a concord build containing
`api::milestones::get_milestone` (or add an equivalent slug-based GET route on
the live server), then re-review. Owner: the concord deploy/API owner. Logged
in the ledger's Blocked table; this branch cannot perform it.

Candidate DOM injected into the live page, before → after:

| width | recovery link | mount height | main text | overflow | doc height |
|---|---|---|---|---|---|
| 1440 | 0→1, 44px, `href=/projects/concord/roadmap` | 151→195px | 204→225 chars | 0 → 0 | 1,294px |
| 390 | 0→1, 44px, same href | 151→195px | 204→225 chars | 0 → 0 | 1,605px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_milestone -v
# RED:  3 tests, 1 FAILED and 1 ERROR (helper/CSS absent; mount guard passed)
# GREEN: Ran 3 tests in 0.132s — OK
curl .../api/v1/projects/concord/milestones/1 -> HTTP 404 (unchanged)
```

Build/deploy deliberately not run: JS/CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 9d2cb31 (see the Done entry in `docs/plans/page-review-ledger.md`).
