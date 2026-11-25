# Page review 19 — `/projects/concord/ranking`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 19.

## Evidence

- Screenshots: `19-ranking-1440.png`, `19-ranking-390.png` (first paint),
  `19-ranking-loaded-1440.png`, `19-ranking-loaded-390.png` (hydrated) and
  `19-ranking-candidate-1440.png`, `19-ranking-candidate-390.png` (injected candidate), all in this directory.
- First paint shows `Loading the ranking…`; after `aria-busy=false` the DOM has
  1 table, 50 rows numbered 1..50 contiguously, 50 `under-tested` badges,
  ratings 1500 and 0 votes on every measured row. Summary: `50 features in
  order. 50 marked under-tested: the uncertainty is still wider than the
  difference between them.` Document overflow 0 at both widths.
- Baseline findings fixed since 2026-11-20: numbering no longer jumps 3→5,
  and the repeated `under test` badge is now explained by the summary line.
- Phone `.table-scroll` has `overflow-x:auto` with scrollWidth 528 / clientWidth
  350, so the 7-column table is reachable; the screenshot shows no visible
  scroll affordance. The first proof attempt with an inline `display:none`
  override kept the hint hidden — corrected by injecting stylesheet-only rules.

## Verdict: GOOD

- GOOD — public read access, honest cold-start caveat, transparent rating/pain/
  weight/priority/votes columns, 50 contiguous row numbers and zero overflow.
- BAD — a 7-column table is clipped at 390px with no visible scroll hint.
  Cost to change now: 20 minutes.
- BAD — 50/50 rows are `under-tested` with 0 votes, so the order is a prior,
  not community signal. Cost: real voting traffic; NOT LANDED — no invented data.
- UGLY — the h1 repeats the breadcrumb slug and the head CTA was 38px tall on
  the live build; the shared `.page-head .btn` rule on this branch makes it 44px.
- SUGGESTION — collapse tied rows and explain that pain is a static heuristic;
  product/API call; NOT LANDED.

## Landed change

Render one phone-only hint above the ranking mount:
`The ranking table scrolls sideways on narrow screens.` CSS hides it by default
and shows it in `@media (max-width:720px)`. Table data, `ranking.js` hooks and
the `Cast more votes` link are untouched.

Decision recorded: keep the scroll hint static and honest rather than adding a
blur fade or a JS scroll indicator — it needs no new API and is fully reversible.

Candidate DOM injected into the live page, before → after:

| width | hint display | hint height | rows | table scrollW/clientW | overflow | main height |
|---|---|---|---|---|---|---|
| 1440 | none → none | 0 → 0px | 50 | 1120/1120 | 0 → 0 | 3139px |
| 390 | none → block | 0 → 20px | 50 | 528/350 unchanged | 0 → 0 | 6095→6115px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_ranking -v
# RED:  3 tests, 2 FAILED (hint absent from Rust markup and CSS)
# GREEN: Ran 3 tests in 0.144s — OK
```

Build/deploy deliberately not run: Rust and CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: cf4e4a7 (see the Done entry in `docs/plans/page-review-ledger.md`).
