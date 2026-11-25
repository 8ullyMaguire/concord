# Page review 01 — `/` (Home)

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 01.

## Evidence

- Screenshots (real browser, consent accepted, copied out of scratch):
  `01-home-1440-banner.png`, `01-home-390-banner.png`, `01-home-1440.png`, `01-home-390.png` in this directory.
- Per-pass DOM readings (1440x1000, 390x844): document overflow 0 at both widths; title
  `🐴 Projects — Concord` (21 chars); one `h1` (`The forge for decisions, not just code.`);
  body text 4778 / 4770 chars; footer present; visible nav links 9; stat line now reads
  `75 Projects` (the 2026-11-20 "0 Projects" defect is gone).
- Phone nav geometry before change: header y=116..293 (height 177px); brand tile at
  x=16..52, y=186..222; `EXPLORE` label at x=-71 (off-screen); `COMMUNITY` label at
  x=2..86, y=210..227, intersecting the brand tile. Nav links sat on three rows
  (y=120, 196, 244). Hero started at y=325.
- Desktop control: header y=54..107 (height 53px), both labels visible at x=386 and x=839,
  one nav row, overflow 0.
- Vision pass: hero is centered headline + paragraph + two CTAs on a pastel gradient with
  no product visual; desktop fold cuts through the feature grid; phone chrome occupies the
  top ~210px; icon chips mix glyph and emoji styles. The "second feature row clipped" claim
  is UNVERIFIED against the DOM (the expected card selector returned 0 elements), so it is
  recorded as an impression, not a finding.

## Verdict: UGLY

- GOOD — the false "0 Projects" stat is fixed (measured 75), footer exists, both widths have
  zero horizontal overflow, one h1, a short title, and readable hero copy. The hero's CTA
  pair stacks cleanly at 390px. Keep these properties.
- BAD — decorative group labels are painted at phone width: `EXPLORE` at x=-71 and
  `COMMUNITY` overlapping the brand tile. Cost to change now: 15 minutes.
- BAD — 13 non-prose controls at 1440px and 14 at 390px are under 44px on at least one axis;
  the nav links measure 363x29 at 1440 and 318x29 at 390. Cost to change now: ~2 hours,
  shared across every page (site-wide row, not this page's patch).
- UGLY — the hero has no product illustration and the pastel gradient is the generic SaaS
  pattern; the page's pitch is "decisions are visible and structured" while showing neither.
  Cost to change now: ~1 day, needs an owner design call; NOT LANDED.
- SUGGESTION — reduce hero padding (~434px tall at 1440) and add one decision-card mock so
  the first feature row reaches above the fold. NOT LANDED; owner-level visual decision.
- UNVERIFIED — the consent notice measured 116px tall at 390px in every capture, including
  after an accept click in this browser session. Whether the cookie failed to persist or the
  harness reset it is not established; filed as a separate row only if re-measured.

## Landed change

Hide `.nav-group-label` and `.nav-separator` inside `@media (max-width: 720px)`. The groups
retain `role="group" aria-label="Explore|Community"`, so semantic grouping survives; all nine
links remain. One CSS declaration block, one targeted source test, no build and no deploy.

Before → after, same live page with the candidate rule injected at 390px:
header height 177 → 149px; `EXPLORE` display `block` → `none`; `COMMUNITY` → `none`;
brand-tile/label intersection gone; hero top y=325 → 297; document overflow 0 → 0.
Desktop control with the same rule injected: header height 53px, labels still `block`, overflow 0.

Gate, run once before the edit (RED) and once after (GREEN):

```
python3 -m unittest tests.unit.test_page_review_nav -v
# RED:  AssertionError: Regex didn't match ... (1 test, FAILED)
# GREEN: Ran 1 test in 0.004s — OK
```

Decision recorded: hide decorative labels rather than add a mobile menu. Rejected: a
hamburger drawer — it hides nine destinations the 2026-11-20 review deliberately kept
visible (D-224), and is a full header rewrite, not the smallest reversible change.

Commit: d9605c7 (see the Done entry in `docs/plans/page-review-ledger.md`).
