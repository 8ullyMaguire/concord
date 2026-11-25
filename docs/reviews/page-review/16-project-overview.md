# Page review 16 — `/projects/concord` (project overview)

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 16.

## Evidence

- Screenshots: `16-project-overview-1440.png`, `16-project-overview-390.png` (before) and
  `16-project-overview-candidate-1440.png`, `16-project-overview-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord — Concord` (20 chars); main innerText
  409 chars; 13 project tabs; document overflow 0; main width 1152px at 1440
  and 382px at 390. The vision claim of a phone-width desktop layout is
  contradicted by these measurements.
- h1 before: innerText `concord\nconcord\nsprout`; HTML was
  `concord<span class="badge badge-slate"> concord</span><span class="badge badge-slate" title="commits, but nothing shipped yet"> sprout</span>`
  — the project name plus a slug badge duplicating it and a stage tag inside
  the heading. 2 badges inside h1 at both widths.
- Description before: 240 chars ending `…a first-class se`; CSS measured
  `overflow: visible`, `-webkit-line-clamp: none`, and `scrollHeight == clientHeight == 45px`.
  The truncation is in the stored data, not in CSS; not fixed here.
- Vision passes also reported a three-line tab wrap at 1440 (13 tabs, wrapping
  is visible), so a sub-nav overflow strategy remains a real open question.

## Verdict: BAD

- GOOD — server-side 404/visibility checks, 13 working project tabs, real
  board/all-project CTAs, stage tooltip and zero document overflow.
- BAD — h1 accessible name was three words (`concord concord sprout`). Cost to change now: 20 minutes.
- BAD — stored description ends mid-word at 240 chars. Cost: a data fix on the
  owning project record; NOT LANDED — no DB writes on this branch.
- UGLY — 13 tabs wrap to three lines on both widths. Cost: half a day including
  an overflow/menu design; NOT LANDED.
- SUGGESTION — drop the redundant slug tag entirely and add a stage legend;
  product call; NOT LANDED.

## Landed change

Close the h1 immediately after the project name and move both badges into a
`.detail-meta` row (flex, wrapped, 0.5rem gap) before the subtitle. Badge text,
tooltips, subtitle, tabs and actions unchanged.

Decision recorded: tags remain visible as metadata; only their role changes.
Rejected: deleting the duplicate slug badge — that changes what is shown rather
than where it is shown, and needs a product decision.

Candidate DOM injected into the live page, before → after:

| width | h1 text | badges in h1 | `.detail-meta` | header height | tabs | overflow |
|---|---|---|---|---|---|---|
| 1440 | `concord\nconcord\nsprout` → `concord` | 2 → 0 | 0 → 1 | 177→210px | 13 | 0 → 0 |
| 390 | same | 2 → 0 | 0 → 1 | 255→288px | 13 | 0 → 0 |

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_project_overview -v
# RED:  4 tests, 2 FAILED and 1 ERROR (meta row absent, CSS rule absent, h1 closed too late)
# GREEN: Ran 4 tests in 0.020s — OK
```

Build/deploy deliberately not run: Rust and CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: a244054 (see the Done entry in `docs/plans/page-review-ledger.md`).
