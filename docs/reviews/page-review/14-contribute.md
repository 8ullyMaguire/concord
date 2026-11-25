# Page review 14 — `/contribute`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 14.

## Evidence

- Screenshots: `14-contribute-1440.png`, `14-contribute-390.png` (before) and
  `14-contribute-candidate-1440.png`, `14-contribute-candidate-390.png` (injected candidate), all in this directory.
- Live DOM before change: title `🐴 Contribute — Concord` (23 chars); main
  innerText 2812 chars; **0 h1 and 0 eyebrows**; **41 `ul.rows > li`** inside
  main (the source caps the work-item read at 40); 0 status pills; main height
  1187px at 1440 and 2441px at 390; document overflow 0 at both widths.
- Items were flat and interleaved by project: Lorebook first, then Commons,
  Whitebois, FicNexus, Threadlight, Streakforge, Zeph, LoreBot, Darkhold,
  StashForge and a fork project — 14 project groups in the live data. One row
  title contained the literal `deny_unknown_fields` identifier.
- Vision passes asked for exactly the h1 and per-project grouping landed below.
  Their claim of a 390px document overflow is contradicted by DOM
  (`scrollWidth - clientWidth = 0`); recorded as an impression, not a defect.

## Verdict: BAD

- GOOD — 40 real open work items with board links, a truthful sign-in line,
  and no overflow at either width.
- BAD — no h1 and no explanation of what the list is. Cost to change now: 20 minutes.
- BAD — flat interleaved list, so "what can I do on project X" needs a full
  scan. Cost to change now: 40 minutes.
- UGLY — no status/priority/date metadata; some rows are findings rather than
  actionable tasks. Cost: a day including feed API fields; NOT LANDED.
- SUGGESTION — make project names into links and dedupe template-generated
  titles; product/data call; NOT LANDED.

## Landed change

Add the shared `.page-head` (eyebrow `Help out`, `h1 Contribute`, 117-char lede)
and group the same rows by project with an `h2` plus a pluralised `N open
item(s)` count. Project order is first-seen order, so the feed's ranking is
preserved. The `/projects/{slug}/board` links, the 24-project / 40-row caps,
bootstrap payload and sign-in line are unchanged.

Decision recorded: group by slug (stable, unique) rather than by display name,
and keep the feed's order instead of re-sorting. Rejected: status pills — the
feed projection carries no status field, so a pill would be invented.

Candidate DOM injected into the live page, before → after:

| width | h1 | eyebrows | project groups | rows | overflow | main height |
|---|---|---|---|---|---|---|
| 1440 | 0 → 1 | 0 → 1 | 0 → 14 | 41 | 0 → 0 | 1187→2559px |
| 390 | 0 → 1 | 0 → 1 | 0 → 14 | 41 | 0 → 0 | 2441→3574px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_contribute -v
# RED:  4 tests, 2 FAILED (heading and grouping absent; links/cap and template guards passed)
# GREEN: Ran 4 tests in 0.010s — OK
```

Build/deploy deliberately not run: Rust changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 4443f63 (see the Done entry in `docs/plans/page-review-ledger.md`).
