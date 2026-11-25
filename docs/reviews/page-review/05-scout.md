# Page review 05 — `/scout` (Scout seed form)

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 05.

## Evidence

- Screenshots: `05-scout-1440.png`, `05-scout-390.png` (before) and
  `05-scout-candidate-1440.png`, `05-scout-candidate-390.png` (injected candidate), all in this directory.
- Live DOM before change: title `🐴 Scout — Concord` (18 chars); one `h1 Scout`;
  main innerText 272 chars; document overflow 0 at both widths; one form
  (`#scout-seed-form`) — the old duplicate wizard is gone; capability count read
  `Scout compares against 18 capability(ies) the catalogue has registered.`
- Form geometry before, 1440 → 390: textarea 201x78 → 201x78, input 185x21 →
  185x21, submit 60x21 → 60x21 with background `rgb(239,239,239)`. The textarea's
  label rendered BELOW its field (label span absent in that markup, measured as
  detached text at y=328 / y≈597); "Exclude projects" wrapped mid-phrase on a phone.
- Vision passes called the form broken at both widths (detached labels, native
  widgets, cramped inline row), the capacity-count wording a template bug, and
  ~650px / ~250px of empty space below. It also reported a purple circle
  overlapping COMMUNITY in the phone nav — the DOM confirms the nav labels are
  still present on the live build; row 1 already hides them on the review branch,
  so this is NOT re-fixed here (a second patch would collide).

## Verdict: BAD

- GOOD — zero overflow at both widths, exactly one form, a real h1, and an honest
  count of 18 registered capabilities.
- BAD — native 21px controls and a 60px primary action inside a 1120px form;
  the form does not use the site's existing `.field`/`.input`/`.textarea`/`.btn`
  design system. Cost to change now: 30 minutes.
- BAD — the `capability(ies)` hack reads as an unrendered template. Cost: 5 minutes.
- UGLY — no placeholder, no loading/validation copy before submit. Cost: included
  for placeholders; loading/result states are a JS change, NOT LANDED.
- SUGGESTION — fill the empty lower half with an adopt/extend/inspire/avoid
  explainer or example ideas. Cost: a day of product copy; NOT LANDED.

## Landed change

Reuse the site's form classes in the existing `#scout-seed-form` raw markup: two
`<label class="field">` wrappers with `<span>` captions, `.textarea` and `.input`
controls with placeholders, and a `.btn.btn-primary` submit. Add two scoped rules,
`#scout-seed-form { max-width: 46rem }` and `#scout-seed-form .btn { min-height: 44px }`.
Pluralise the count in Rust (`capability` / `capabilities`) instead of printing a
pluralisation template. Field ids, names, `rows`, form structure and every JS
hook are unchanged.

Decision recorded: adopt the existing shared classes rather than write Scout-only
CSS. Rejected: a bespoke `.scout-seed-*` style set, which would have made this form
drift from every other form again.

Candidate DOM injected into the live page, before → after:

| width | textarea | input | submit | label above field | count | overflow |
|---|---|---|---|---|---|---|
| 1440 | 201x78 | 185x21 | 60x21 grey | no | `18 capability(ies)` | 0 → 0 |
| 390 | 201x78 | 185x21 | 60x21 grey | no | `18 capability(ies)` | 0 → 0 |
| 1440 after | 736x108 | 736x41 | 79x44 `rgb(95,98,234)` | yes | `18 capabilities` | 0 |
| 390 after | 350x108 | 350x41 | 79x44 `rgb(95,98,234)` | yes | `18 capabilities` | 0 |

Gate, RED before and GREEN after (the test's source scope was corrected after the
first RED run so it did not swallow the following helper function):

```
python3 -m unittest tests.unit.test_page_review_scout -v
# RED:  3 tests, FAILED (pluralisation, classes, 44px rule all absent)
# GREEN: Ran 3 tests in 0.007s — OK
```

Build/deploy deliberately not run: Rust and CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 203f9ee (see the Done entry in `docs/plans/page-review-ledger.md`).
