# Page review 18 — `/projects/concord/rank`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 18.

## Evidence

- Screenshots: `18-rank-1440.png`, `18-rank-390.png` (before) and
  `18-rank-candidate-1440.png`, `18-rank-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: rank features — Concord` (35 chars);
  h1 `Rank features · concord`; lede 185 chars; **0 `.rank-card`s**; gate text
  `🔑 / Sign in to rank / Votes are weighted … Sign in or create one …`;
  document overflow 0. The signed-out gate is the honest one the baseline praised.
- Actions before: gate links `Sign in` 44x19 and `create one` 70x19, and
  `See the ranking` 137x38 — all below the 44px target used elsewhere.
- No preview pair, feature count or pending-comparison count is rendered to an
  anonymous reader; the baseline finding still holds.

## Verdict: GOOD

- GOOD — the pairwise lede explains both method and rationale; the gate gives a
  reason for the account requirement, offers sign-in and registration, and
  keeps the ranking publicly readable.
- GOOD — no false state, no invented counts, zero overflow.
- BAD — three action targets measured 19/19/38px. Cost to change now: 15 minutes.
- UGLY — the gate is the entire content, with no sample pair or pending count;
  cost: half a day including an anonymous-safe preview API; NOT LANDED.
- SUGGESTION — reconcile the three nearby labels (tab `Vote`, `Ranking`, h1
  `Rank features`) and explain "demonstrated contribution"; product call; NOT LANDED.

## Landed change

Add `#rank-root .empty-state-description a { display:inline-flex; align-items:center;
min-height:44px }`. The `See the ranking` button already inherits the shared
`.page-head .btn { min-height:44px }` rule added in row 15; both rules were
injected for the live proof because the served CSS predates this branch. Gate
copy, links, hrefs, JS and progress mount unchanged.

Decision recorded: keep the gate's honest explanation and only fix the measured
tap targets. Rejected: a blurred sample pair or pending count — the anonymous
API does not publish one, and inventing a number is forbidden.

Candidate DOM injected into the live page, before → after:

| width | `Sign in` | `create one` | `See the ranking` | cards | overflow | main height |
|---|---|---|---|---|---|---|
| 1440 | 19→44px | 19→44px | 38→44px | 0 | 0 → 0 | 870px |
| 390 | 19→44px | 19→44px | 38→44px | 0 | 0 → 0 | 889→917px |

Gate, RED before and GREEN after (one guard string was corrected from Rust to
the JS-owned copy before the first patch):

```
python3 -m unittest tests.unit.test_page_review_rank -v
# RED:  3 tests, 1 FAILED after correction (rank-specific 44px rule absent)
# GREEN: Ran 3 tests in 0.375s — OK
```

Build/deploy deliberately not run: CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 6f6b675 (see the Done entry in `docs/plans/page-review-ledger.md`).
