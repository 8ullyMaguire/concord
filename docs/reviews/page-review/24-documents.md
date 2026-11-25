# Page review 24 — `/projects/concord/documents`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 24.

## Evidence

- Screenshots: `24-documents-1440.png`, `24-documents-390.png` (before) and
  `24-documents-candidate-1440.png`, `24-documents-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: Documents — Concord` (31 chars);
  main 6524 chars (1440) / 6410 (390); 6 kinds (README 3, Spec 5, Plan 3,
  Decisions 1, Changelog, Wiki); 3 selected-kind documents, all with distinct
  titles (`Handoff for the implementing agent`, `Premise`, `Concord — README`)
  and one consistent date format `2026-10-02`; document overflow 0.
- Baseline's 241px overflow is fixed: code spans live in `pre.md-code` with
  `overflow-x:auto`, scrollWidth 633 / clientWidth 348 at 390px.
- Reader actions measured 40px, search input 37px at both widths.

## Verdict: GOOD

- GOOD — functional kinds rail, document list, reader pane, anchored contents,
  Copy markdown action, ISO dates consistent between list and reader, no
  page-level overflow, and no duplicate README entry.
- BAD — search 37px and two reader actions 40px. Cost to change now: 15 minutes.
- BAD — two of three documents show `0 B`; cost: a data fix on those records,
  NOT LANDED — no DB writes on this branch.
- UGLY — two overlapping project nav rows and a title/H1 echo in the reader;
  cost: a day including a shell change; NOT LANDED — affects every project page.
- SUGGESTION — de-emphasise 0 B documents, give Changelog/Wiki real counts, and
  keep inline code from breaking mid-token; product/data calls; NOT LANDED.

## Landed change

Two scoped CSS rules: `.doc-search .input { min-height:44px }` and
`.doc-head .detail-actions .btn { min-height:44px }`. No JS, search behaviour,
document data or reader markup changed.

Decision recorded: fix the three measured controls only. Rejected: a global
`.btn` min-height — too broad for one page's finding.

Candidate DOM injected into the visible live page, before → after:

| width | search | Copy markdown | Back to project | code scroll | overflow | doc height |
|---|---|---|---|---|---|---|
| 1440 | 37→44px | 40→44px | 40→44px | 633/406 auto, unchanged | 0 → 0 | 4827→4834px |
| 390 | 37→44px | 40→44px | 40→44px | 633/348 auto, unchanged | 0 → 0 | 6392→6402px |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_documents -v
# RED:  3 tests, 2 FAILED (both scoped CSS rules absent; mount guard passed)
# GREEN: Ran 3 tests in 0.007s — OK
```

Build/deploy deliberately not run: CSS changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 17ac735 (see the Done entry in `docs/plans/page-review-ledger.md`).
