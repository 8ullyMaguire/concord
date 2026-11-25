# Page review 04 — `/notifications` (signed-out gate)

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 04.

## Evidence

- Screenshots: `04-notifications-1440.png`, `04-notifications-390.png` in this directory.
- Live DOM before change: title `🐴 Notifications — Concord` (26 chars); `main.innerText`
  was **61 chars** at both widths (one sentence plus a bare `Sign in` link); no `h1` in
  the page — only the footer's three h2 group labels; document overflow 0 at both widths;
  main rect 1152x870 at 1440 and 382x714 at 390.
- Vision pass called the gate orphaned in ~800px (1440) / ~440px (390) of empty canvas,
  with a too-weak sign-in link and no page heading. It also said "no footer"; the DOM
  measured a footer at y=977 / y=1007, so that specific claim is an impression, not a defect.
- Spec check before writing copy: `docs/specs/notification-spec.md` allows exactly two
  kinds (`feature_removed`, `complaint_rejected`) and explicitly excludes votes,
  comments and rank changes. The 2026-11-20 suggestion to list "votes, filings, replies"
  would have advertised events the product never sends, so it was rejected.

## Verdict: BAD

- GOOD — the gate honestly says the inbox is private instead of rendering an empty list,
  the nav marks Notifications active, and both widths have zero horizontal overflow.
- BAD — 61 characters of main text, no h1, and a bare text link as the only action.
  Cost to change now: 30 minutes.
- UGLY — the gate did not say what an inbox notification is, so a visitor could not tell
  whether signing in was worth it. Cost: included in the change below.
- SUGGESTION — vertically centre the gate in the remaining space; cosmetic and shared
  with every short page, NOT LANDED.
- SUGGESTION — compact the 54px / 116px consent notice; site-wide and gates writes;
  NOT LANDED.

## Landed change

Replace the anonymous gate with the existing page/empty-state components: `h1 Notifications`,
breadcrumb and lede, `This inbox is private.`, one paragraph naming the only two real
notice kinds, and a primary `btn btn-primary` Sign in button. Add one scoped CSS rule
`.empty-state .btn { min-height: 44px }` — the shared `.btn` measured 77x38, below the
44px tap target used elsewhere.

Decision recorded: name only `feature_removed` and `complaint_rejected`, in prose, from
the spec. Rejected: the older "votes, filings, replies" copy, which would have been
operator-authored fiction.

Candidate DOM injected into the live page, before → after:

| width | main text | headings | Sign in control | overflow |
|---|---|---|---|---|
| 1440 | 61 chars | no h1 | bare text link | 0 → 0 |
| 390 | 61 chars | no h1 | bare text link | 0 → 0 |
| 1440 with candidate | 295 chars | `H1:Notifications` | 77x44 indigo (`rgb(95,98,234)`) | 0 |
| 390 with candidate | 295 chars | `H1:Notifications` | 77x44 indigo | 0 |

Gate, RED before and GREEN after (the tap-target assertion was added after the first
green run, when the candidate button measured 77x38):

```
python3 -m unittest tests.unit.test_page_review_notifications -v
# RED:  4 tests, FAILED (h1 absent, btn btn-primary absent, 44px rule absent)
# GREEN: Ran 4 tests in 0.012s — OK
```

Build/deploy deliberately not run: Rust handler and CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on thinkcentre
before any deploy.

Commit: 6c550cb (see the Done entry in `docs/plans/page-review-ledger.md`).
