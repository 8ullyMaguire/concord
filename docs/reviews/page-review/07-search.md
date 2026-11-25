# Page review 07 — `/search`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 07.

## Evidence

- Screenshots: `07-search-1440.png`, `07-search-390.png` (before) and
  `07-search-candidate-1440.png`, `07-search-candidate-390.png` (injected candidate), all in this directory.
- Live DOM before change: title `🐴 Search — Concord` (19 chars); `h1 Search` with
  eyebrow DISCOVER and a lede; main innerText 2562 chars; document overflow 0 at
  both widths. The form has an id-less GET action `/search`, a 785x47 query input
  (316x47 at 390), a 192x47 tag input (316x47 at 390) with **no accessible name**,
  and an 85x45 / 316x45 primary button.
- Result count line: `75 project(s) in the catalogue — every one you may see.`
  DOM counted **75 `li` result items** and **0 pager links/buttons** at both widths;
  main height 4291px at 1440 and 15980px at 390. Every result card contains only
  the project name and one health pill (first item: `PieFed (upstream pyfedi)` +
  `health unmeasured`).
- Vision passes called the content-poor cards and absent pager the biggest
  problems, and the unlabelled tag field a close third. They also said Taxonomy
  was clipped at 390 and a circle overlapped COMMUNITY; the DOM measured overflow
  0, and row 1 already hides the nav labels on this branch, so neither is
  re-patched here (the Taxonomy claim is an impression).

## Verdict: BAD

- GOOD — real h1/eyebrow/lede, styled 45–47px controls, zero overflow, honest
  count, and health explicitly marked `unmeasured` where no score exists.
- BAD — the tag input had no accessible name and neither input said how they
  combine. Cost to change now: 20 minutes.
- BAD — 75 results rendered in one list with no pager or "load more"; main height
  15980px on a phone. Cost: a day, including a DB/API pagination parameter —
  `concord_db::search::search` takes an actor id, not an offset. NOT LANDED.
- UGLY — cards show only name + health, so a reader cannot tell projects apart;
  no description, tags, language or updated date. Cost: half a day; NOT LANDED.
- SUGGESTION — pluralise the count ("75 projects") and rename the redundant
  "Search projects" label; NOT LANDED (copy product call).

## Landed change

Give the tag input `aria-label="Tag filter"` and add one `.form-hint` paragraph
after the form: "The tag filter narrows the name, description and tag results;
leave it blank to search every project." The query input, form action, result
read and cards are untouched.

Decision recorded: explain the existing AND-combination rather than merge the
two inputs; merging would change the query URL contract and needs an owner call.

Candidate DOM injected into the live page, before → after:

| width | tag accessible name | hint | main text | overflow |
|---|---|---|---|---|
| 1440 | null | absent | 2562 chars | 0 → 0 |
| 390 | null | absent | 2562 chars | 0 → 0 |
| 1440 after | `Tag filter` | 101 chars at y=426, 19px high | 2665 chars | 0 |
| 390 after | `Tag filter` | 101 chars at y=740, 38px high | 2665 chars | 0 |

No build/deploy was run: Rust changed and this host cannot compile the project
(glibc mismatch); live site still serves `065e0a9`. Compile on thinkcentre before
any deploy.

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_search -v
# RED:  3 tests, 2 FAILED (accessible name and hint absent; untouched-field guard passed)
# GREEN: Ran 3 tests in 0.004s — OK
```

Commit: ca4b846 (see the Done entry in `docs/plans/page-review-ledger.md`).
