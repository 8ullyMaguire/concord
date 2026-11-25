# Page review 12 — `/curation`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 12.

## Evidence

- Screenshots: `12-curation-1440.png`, `12-curation-390.png` (first paint),
  `12-curation-loaded-1440.png`, `12-curation-loaded-390.png` (after the queue settles) and
  `12-curation-candidate-1440.png`, `12-curation-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at first paint: title `🐴 Curation — Concord` (21 chars); main innerText
  182 chars; notice `2 item(s) are waiting for a curator.`; status `Loading…`;
  **0 h1 and 0 eyebrows**; overflow 0 at both widths.
- After waiting for the async queue: status `2 shown.` and **2 cards** at both
  widths; main 658 chars; the two cards have identical visible text
  (`ACT · FEATURE.REJECT · APPLIED`, `feature:5752`, same rationale).
  The API read through the page's own helper returned ids `9073` and `9072` with
  that same target and summary — two distinct records, not a double render.
  Whether both acts are legitimate is UNVERIFIED and not changed here.
- The baseline "queue remains Loading…" impression is contradicted by the
  settled read: it changes to `2 shown.` within the 10s poll. Recorded as a
  timing observation, not a stuck queue.
- `concord_db::curation::Filter::default()` has `state: ""` (all states), so the
  notice's "waiting for a curator" claim was false for these applied acts.

## Verdict: BAD

- GOOD — the queue loads, filters and search are present, and no layout overflows.
- BAD — no h1 (0) and a status sentence doing a heading's job. Cost to change now: 20 minutes.
- BAD — the notice claimed pending work from an all-states read, and used the
  `item(s)` template. Cost: 20 minutes.
- UGLY — two visible cards with identical text make "2 shown." look like a
  rendering bug; the controls are 19–21px tall on a 390px screen. Cost: a day
  including a curator-data decision; NOT LANDED.
- SUGGESTION — hide "Hide my own work and votes" for signed-out readers and
  link "Sign in to vote"; product/auth call; NOT LANDED.

## Landed change

Add the shared `.page-head` (eyebrow `Review`, `h1 Curation`, 113-char lede) and
rewrite the notice to name the log: `Nothing is in the curation log.` /
`N item(s) in the curation log.` with real singular/plural, or `N items shown,
and more follow.` when a cursor exists. Filters, cards, API and JS untouched.

Decision recorded: call it a log, not a waiting queue — `Filter::default()`
reads every state. Rejected: changing the default filter to `pending`, which
would alter what curators see and needs a data owner.

Candidate DOM injected into the live page, before → after:

| width | h1 | eyebrow | notice | status | cards | overflow | main height |
|---|---|---|---|---|---|---|---|
| 1440 | 0 → 1 | 0 → 1 | `2 item(s) are waiting for a curator.` → `2 items in the curation log.` | `2 shown.` | 2 | 0 → 0 | 870px |
| 390 | 0 → 1 | 0 → 1 | same | `2 shown.` | 2 | 0 → 0 | 714→827px |

Gate, RED before and GREEN after (the first green attempt failed because the
new explanatory comment repeated the retired phrase; the comment was reworded):

```
python3 -m unittest tests.unit.test_page_review_curation -v
# RED:  4 tests, 3 FAILED (waiting claim, log name and heading absent; hook guard passed)
# GREEN: Ran 4 tests in 0.015s — OK
```

Build/deploy deliberately not run: Rust changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 31c48e6 (see the Done entry in `docs/plans/page-review-ledger.md`).
