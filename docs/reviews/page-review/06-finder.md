# Page review 06 — `/finder`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 06.

## Evidence

- Screenshots: `06-finder-1440.png`, `06-finder-390.png` (before) and
  `06-finder-candidate-1440.png`, `06-finder-candidate-390.png` (injected candidate), all in this directory.
- Live DOM before change: title `🐴 Finder — Concord` (19 chars); main innerText 761
  chars; document overflow 0 at both widths; statistics 75 / 64 / 12 / 9 — the
  duplicate 64 from the 2026-11-20 audit is gone; 12 capability dimensions are
  listed (`cap:*` keys included) and ALL 12 are present in the DOM (ul 1120x307 at
  1440 and 350x307 at 390, `overflow: visible`, no clipping or pagination). The
  audit's "list is cut off" finding is therefore a viewport-fold impression, not
  a clipped list.
- No `h1` in the page: the only in-page heading was `H3 What it asks about`.
  Seed input 185x21, submit 92x21 with background `rgb(239,239,239)` at both widths.
  The copy said "the interactive flow arrives with the frontend bundle".
- Vision passes called the native seed controls the worst problem, noted the
  missing h1 and developer-speak, and reported a phone-nav avatar overlapping
  COMMUNITY. That overlap is visible on the live build but already fixed on this
  branch by row 1; it is not re-patched here.

## Verdict: BAD

- GOOD — honest, sourced numbers (75 / 64 / 12 / 9), zero overflow, all 12
  dimensions rendered, and working wizard ids under `#finder-root`.
- BAD — native 21px controls for the page's only action, no h1, and a sentence
  about a "frontend bundle" instead of what a visitor must do. Cost to change now: 30 minutes.
- UGLY — raw `cap:` prefixes and 12 one-per-line bullets eat 307px of height.
  Cost: half a day including data-key semantics; NOT LANDED.
- SUGGESTION — compact the four statistics into one row; ~150px reclaimed at
  1440; NOT LANDED (site-wide stats layout call).
- SUGGESTION — investigate why `.btn-primary` on a `<button>` stayed grey in full
  page injects while a direct selector turned it indigo in isolated probes.
  Cause UNVERIFIED; no colour claim is made below.

## Landed change

Add `h1 Finder`, replace the implementation note with "Sign in to start answering
questions.", and rebuild the seed form from the site's shared `.field`/`.input`/
`.btn btn-primary` classes with a placeholder. All ids, names, the category chips
container and every JS hook are unchanged. Add two scoped CSS rules
(`#finder-seed-form { max-width: 46rem }`, `#finder-seed-form .btn { min-height: 44px }`).

Decision recorded: fix the action and the reader-facing copy; leave the raw
capability keys alone. Rejected: renaming data keys without a spec for their
meaning, and a second nav fix that would collide with row 1.

Candidate DOM injected into the live page, before → after:

| width | seed input | submit | h1 | copy | overflow |
|---|---|---|---|---|---|
| 1440 | 185x21 | 92x21 grey | none | `...frontend bundle` | 0 → 0 |
| 390 | 185x21 | 92x21 grey | none | `...frontend bundle` | 0 → 0 |
| 1440 after | 736x41 | 88x44 | `Finder` | `Sign in to start answering questions.` | 0 |
| 390 after | 350x41 | 88x44 | `Finder` | `Sign in to start answering questions.` | 0 |

Background colour of the candidate submit was `rgb(239,239,239)` in the repeated
full-page injects; isolated single-element probes produced `rgb(95,98,234)` with
a direct attribute selector. The disagreement is recorded, not resolved here.

Gate, RED before and GREEN after:

```
python3 -m unittest tests.unit.test_page_review_finder -v
# RED:  4 tests, FAILED (h1, form classes, copy and 44px rule all absent)
# GREEN: Ran 4 tests in 0.056s — OK
```

Build/deploy deliberately not run: Rust and CSS changed, this host cannot compile
the project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 73c1546 (see the Done entry in `docs/plans/page-review-ledger.md`).
