# Page review 15 — `/lists`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 15.

## Evidence

- Screenshots: `15-lists-1440.png`, `15-lists-390.png` (before) and
  `15-lists-candidate-1440.png`, `15-lists-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 Lists — Concord` (18 chars), `text/html`,
  branded chrome with 1 nav, 4 headings, body 568/560 chars, document overflow 0;
  main innerText 109 chars: `Lists / Lists belong to projects. Open a project and use its Lists tab to browse or rank one. / Browse projects`.
  The 2026-11-20 raw-JSON 404 (`{"code":"not_found"}`) is fixed — this is no longer a broken route.
- The home page still has 1 link with `href=/lists`, labelled "Awesome Lists /
  Collaborative databases … / Browse lists →". The landing page offers zero
  lists and one CTA to `/projects`.
- CTA before: `141x40px`, `btn btn-secondary`, background `rgb(241,245,249)`.
  No eyebrow; the h1 carried the page alone.
- Vision passes called the page a stub and the tile a bait-and-switch; recorded
  as an impression about content strategy, with the DOM numbers above as proof
  of the thin page. Their 390px nav-overflow claim is contradicted by DOM
  (`scrollWidth - clientWidth = 0`).

## Verdict: GOOD (thin)

- GOOD — a branded, linked route that no longer returns raw JSON; clear h1 and
  honest copy about where lists live; zero overflow.
- BAD — a home tile promising "Awesome Lists" lands on a page with 0 lists.
  Cost to change now: a day including a cross-project list API; NOT LANDED.
- UGLY — 141x40px CTA below the 44px target used elsewhere. Cost: 15 minutes (landed below).
- SUGGESTION — either build a real cross-project list index or deep-link the
  tile into a project's Lists tab; product call; NOT LANDED.

## Landed change

Wrap the h1, copy and CTA in the shared `.page-head` (eyebrow `Navigate`) and
add `.page-head .btn { min-height: 44px }`. The copy, `/projects` href and
button class are unchanged.

Decision recorded: fix the measured tap target without changing where the CTA
goes. Rejected: building a list index or repointing the home tile — both need a
product decision and an API that lists live inside projects.

Candidate DOM injected into the live page, before → after:

| width | eyebrow | CTA | main text | overflow | main height |
|---|---|---|---|---|---|
| 1440 | 0 → 1 | 141x40 → 141x44px | 109→118 chars | 0 → 0 | 870px |
| 390 | 0 → 1 | 141x40 → 141x44px | 109→118 chars | 0 → 0 | 714px |

Gate, RED before and GREEN after (one brittle href assertion was corrected before the first patch):

```
python3 -m unittest tests.unit.test_page_review_lists -v
# RED:  4 tests, 2 FAILED after correcting the assertion (page-head and 44px rule absent)
# GREEN: Ran 4 tests in 0.039s — OK
```

Build/deploy deliberately not run: Rust and CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 8ab718a (see the Done entry in `docs/plans/page-review-ledger.md`).
