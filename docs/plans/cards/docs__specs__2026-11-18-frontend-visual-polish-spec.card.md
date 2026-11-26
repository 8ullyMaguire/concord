# docs/specs/2026-11-18-frontend-visual-polish-spec.md — plan card

Source: `docs/specs/2026-11-18-frontend-visual-polish-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

- No CSS rewrite: `crates/web/assets/css/style.css` already contains every class the Go page used (`.hero`, `.grid-responsive-3`, `.icon-tile`, `.stats-strip`, `.grid-4`, `.explore-title`, `.flip-section`, `.fade-in`). Only add a rule for the catalogue list if it remains unstyled.
- No new framework, Svelte bundle, hydration layer, API shape change, auth change, or step-3 `lib.rs` move.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

2. `/projects/{slug}` renders "Could not load project" for every project even though all fourteen API fetches return 200. Browser exception capture shows `ReferenceError: mutant is not defined` at `project-render.js:37` in `panelEmpty()`. A mutation-test token was committed to production JS. The stray `"` seen in the screenshot is the same broken tree's text node.
- Prove the result in a real browser at desktop and mobile widths, with screenshots reviewed by vision, plus DOM assertions and the existing gate/probes.
- No change to the consent notice, session handling, or the 132-page gate contract.
1. `cargo check -p concord-app --locked` and `cargo test -p concord-web` (if tests exist) exit 0 on thinkcentre.
2. Stamped gate on the new code HEAD: `gate: PASS`, `pages: 132/132 ok`, rate probe PASS; `/version` equality true after `make -o release deploy`.

## RED/GREEN evidence

2. `/projects/{slug}` renders "Could not load project" for every project even though all fourteen API fetches return 200. Browser exception capture shows `ReferenceError: mutant is not defined` at `project-render.js:37` in `panelEmpty()`. A mutation-test token was committed to production JS. The stray `"` seen in the screenshot is the same broken tree's text node.
- Remove the `mutant` token from `panelEmpty()` so project overviews render.
