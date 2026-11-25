# Page review 09 — `/projects/new`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 09.

## Evidence

- Screenshots: `09-new-project-1440.png`, `09-new-project-390.png` (before) and
  `09-new-project-candidate-1440.png`, `09-new-project-candidate-390.png` (injected candidate), all in this directory.
- Live DOM before change: title `🐴 Start a project — Concord` (28 chars); main
  innerText 294 chars; document overflow 0 at both widths; **13 `nav.detail-tabs a`
  links** ("Overview" active) pointing into a project that does not exist, wrapping
  to three lines at 390px; no `h1` in the page (only an `h2 Start a project`).
- Create-form inputs measured 1120x21 at 1440 and 350x21 at 390; submit 1120x21 /
  350x21 with background `rgb(239,239,239)`. The intent input measured 185x21 at
  both widths with a placeholder truncated at "converts CSV f…".
- Source check: `shell::tab_for` treated any second path segment as a slug, so
  `/projects/new` became a project slug. `new_project` had no h1 and used the
  dead auth classes pattern identified in row 2.

## Verdict: BAD

- GOOD — the idea-first framing is right, labels exist for all four fields,
  and the live duplicate-search mount (`intent-results`) is present.
- BAD — 13 phantom project tabs and a false "Overview" active state on a page
  for a project that does not exist. Cost to change now: 15 minutes.
- BAD — no h1 and browser-default 21px form controls including a full-width grey
  submit. Cost: 30 minutes.
- UGLY — the hero intent input is only 185x21 with a clipped example; the page's
  own promise is carried by the least prominent control. Cost: half a day with
  the live similarity script; NOT LANDED.
- SUGGESTION — derive slug from name and add a breadcrumb "Projects → New";
  product calls; NOT LANDED.

## Landed change

1. `shell::tab_for` excludes the reserved slug `new`, so no project tab strip is
   rendered on this route. The existing `{` placeholder exclusion stays.
2. `h2 Start a project` becomes `h1 Start a project`.
3. The create form reuses `.auth-label` / `.auth-input` / `.btn.btn-primary.auth-submit`,
   and a scoped `#create-form { max-width: 26rem }` caps the desktop fields to the
   same width as the auth cards. Ids, names, `required`, placeholders, the intent
   mount and the status line are untouched.

Decision recorded: fix the false project context first, then the form. Rejected:
a CSS-only hide of the tabs, which would leave `tab_for` wrong for every other
caller; and a bespoke create-form style set, which would drift from the auth pages.

Candidate DOM injected into the live page, before → after:

| width | tabs | h1 | name input | submit | overflow |
|---|---|---|---|---|---|
| 1440 | 13 | 0 | 1120x21 | 1120x21 grey | 0 → 0 |
| 390 | 13 | 0 | 350x21 | 350x21 grey | 0 → 0 |
| 1440 candidate | 0 | `Start a project` | 416x46 | 416x44 | 0 |
| 390 candidate | 0 | `Start a project` | 350x46 | 350x44 | 0 |

The candidate submit's background stayed `rgb(239,239,239)` in these injects, the
same unresolved behaviour recorded in row 6; no colour improvement is claimed.

Gate, RED before and GREEN after (the width-cap assertion was added after the
first green run, when the styled form measured 1120px wide on desktop):

```
python3 -m unittest tests.unit.test_page_review_new_project -v
# RED:  5 tests, FAILED (tabs, h1, form classes, width cap absent; hook guard passed)
# GREEN: Ran 5 tests in 0.054s — OK
```

Build/deploy deliberately not run: Rust and CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 78d2af7 (see the Done entry in `docs/plans/page-review-ledger.md`).
