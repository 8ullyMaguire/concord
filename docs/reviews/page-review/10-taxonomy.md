# Page review 10 — `/taxonomy`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 10.

## Evidence

- Screenshots: `10-taxonomy-1440.png`, `10-taxonomy-390.png` (before) and
  `10-taxonomy-candidate-1440.png`, `10-taxonomy-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 Taxonomy — Concord` (21 chars); `h1 Taxonomy`;
  main innerText 1976 chars; document overflow 0; main height 1822px at 1440 and
  3006px at 390; 42 server-rendered chips with **42 unique labels**, **0 id-suffixed
  labels** and **0 duplicate labels** — the 2026-11-20 findings about duplicates
  and leaked internal ids are fixed, and every chip carries a `(count)`.
- Lede before: `42 distinct ratified tag(s) from 68 rows, grouped by namespace.`
  (63 chars). The JS panel had replaced its loading text (0 loading paragraphs),
  but its own chip list still showed `performance` twice, `adult` four times,
  `forum` five times, and **0 elements with a suggested marker** while its
  subline says "Suggested tags are machine-inferred and marked as such".
- Public cloud chips measured 36px tall at both widths — under the 44px target
  used elsewhere.

## Verdict: BAD

- GOOD — clear h1/eyebrow, namespace grouping, deduplicated public cloud with
  per-tag counts, zero overflow, and a live proposal panel.
- BAD — the lede exposed the template hack `tag(s)` and database word "rows".
  Cost to change now: 15 minutes.
- BAD — the interactive panel contradicts its own promise: 0 suggested markers
  while claiming suggested tags are marked, and raw duplicate chips beside the
  deduplicated cloud. Cost: a day including the taxonomy JS and data flags; NOT LANDED.
- UGLY — 42 cloud chips at 36px tall. Cost: 15 minutes (landed below).
- SUGGESTION — rename "(no namespace)" to "Uncategorized" and demote the cloud
  group headings below the panel heading; product copy call; NOT LANDED.

## Landed change

Rewrite the lede with real pluralisation and plain language:
`42 unique tags from 68 ratified entries, grouped by namespace.` Add
`.tags[data-cloud="1"] a { min-height: 44px }`. Grouping, labels, counts,
hrefs, dedupe and the interactive panel are untouched.

Decision recorded: "entries" describes the ratified rows without claiming they
are projects (the source comment says duplicates may record different projects'
histories). Rejected: "68 tagged projects", which the data does not support.

Candidate DOM injected into the live page, before → after:

| width | lede | cloud chip height | chips | overflow | main height |
|---|---|---|---|---|---|
| 1440 | `tag(s)` / `rows`, 63 chars | 36px | 42 | 0 → 0 | 1822→1864px |
| 390 | same | 36px | 42 | 0 → 0 | 3006→3116px |
| both after | `unique tags` / `ratified entries` | 44px | 42 | 0 | as above |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_taxonomy -v
# RED:  3 tests, 2 FAILED (pluralisation and 44px rule absent; dedupe guard passed)
# GREEN: Ran 3 tests in 0.014s — OK
```

Build/deploy deliberately not run: Rust and CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 02ae765 (see the Done entry in `docs/plans/page-review-ledger.md`).
