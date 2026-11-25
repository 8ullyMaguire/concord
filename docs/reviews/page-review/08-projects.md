# Page review 08 — `/projects` (catalogue)

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 08.

## Evidence

- Screenshots: `08-projects-1440.png`, `08-projects-390.png` (before) and
  `08-projects-candidate-1440.png`, `08-projects-candidate-390.png` (injected candidate), all in this directory.
- Live DOM before change: title `🐴 Projects — Concord` (21 chars); `h1 Projects`
  with eyebrow CATALOGUE; main innerText 14564 chars; document overflow 0 at both
  widths; **75 `li` project cards** and **0 pager controls** at both widths; main
  height 4134px at 1440 and 15711px at 390.
- Lede before: `75 projects in the catalogue` (28 chars). Descriptions are already
  clamped to 3 lines (`-webkit-line-clamp: 3` measured on `.project-card-desc`),
  so the audit's "consistent two-line clamp" would truncate MORE, not fix a mid-sentence cut.
- Source check before writing the cue: `concord_db::projects::list_projects`
  orders by `p.id` (`crates/db/src/projects.rs:155`), so "the order they were added"
  is a claim the code supports. Stage badges already carry a `title` tooltip with
  the maintainer's own reason, so the vision claim "no legend" is an impression
  about hover-only explanation, not an absent explanation.
- Vision passes also reported a phone-nav circle overlapping COMMUNITY and
  Taxonomy being clipped; the overlap is already fixed on this branch by row 1
  and DOM overflow measures 0, so neither is re-patched here.

## Verdict: BAD

- GOOD — strong h1/eyebrow, a real "Start a project" CTA, cards with name,
  description and stage badges, zero overflow, and a truthful count.
- BAD — 75 cards with no pager and no statement that all are shown or how they
  are ordered. Cost to change now: 15 minutes (cue only).
- BAD — descriptions end mid-sentence because the data itself is long and the
  clamp is 3 lines; there is no structured metadata row. Cost: half a day; NOT LANDED.
- UGLY — stage names (`sprout`, `seed`) are explained only on hover, and the
  15711px phone page has no way to jump to a project. Cost: a day including a
  client-side index; NOT LANDED.
- SUGGESTION — add sort/filter controls next to the count; 75 unordered cards
  cannot be scanned. Needs an owner decision on default sort; NOT LANDED.

## Landed change

Extend the lede to `75 projects in the catalogue — all shown, in the order they
were added.` No card markup, CSS, badge or query order was changed.

Decision recorded: state the existing order rather than invent a "recently
active" sort the query does not implement. Rejected: a pager without a DB/API
offset parameter, and a 2-line clamp that would remove information.

Candidate DOM injected into the live page, before → after:

| width | lede | cards | pager | lede height | overflow |
|---|---|---|---|---|---|
| 1440 | 28 chars | 75 | 0 | 26px | 0 → 0 |
| 390 | 28 chars | 75 | 0 | 26px→51px | 0 → 0 |
| 1440 after | 71 chars | 75 | 0 | 26px | 0 |
| 390 after | 71 chars | 75 | 0 | 51px | 0 |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_projects -v
# RED:  3 tests, 2 FAILED (count cue and order cue absent; untouched-card guard passed)
# GREEN: Ran 3 tests in 0.019s — OK
```

Build/deploy deliberately not run: Rust changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on thinkcentre
before any deploy.

Commit: c920de2 (see the Done entry in `docs/plans/page-review-ledger.md`).
