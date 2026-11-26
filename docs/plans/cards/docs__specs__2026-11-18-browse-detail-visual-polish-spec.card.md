# docs/specs/2026-11-18-browse-detail-visual-polish-spec.md — plan card

Source: `docs/specs/2026-11-18-browse-detail-visual-polish-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

first: `docs/specs/2026-11-18-visual-directions.md`. Direction A (refined indigo/slate) is the working choice because
- Direction A; see `docs/specs/2026-11-18-visual-directions.md` for the four options and the rejected alternatives.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

The owner scoped this pass to the **main browse/detail pages only** and asked for the visual directions to be written
  adding a new page is a public-behaviour change the owner did not request in this pass.
- No new data semantics: duplicate taxonomy names and imported numeric suffixes remain visible; the gate requires one
- Assets are cache-busted with the build stamp from `crate::version()`; verify the stamp, not a guessed hash.
| R6 | Active nav state reflects the route | browser: one `.site-nav a.active` with the expected `href` on `/projects`, `/taxonomy`, `/projects/suki` |
| R9 | Unit tests cover the nav-active rule | `cargo test -p concord-web --lib`: 3 baseline + 4 helper tests + 2 live-document tests = 9 passed |
| R10 | Gate and live probe prove the landing | `make gate`: `gate: PASS`; `make -o release deploy`; `probe_security_headers`: PASS; `anonymous_walk`: PASS |
- Commits: one code commit with the measured gate line, one docs commit, one vault commit, pushed with `make push`.

## RED/GREEN evidence

| R9 | Unit tests cover the nav-active rule | `cargo test -p concord-web --lib`: 3 baseline + 4 helper tests + 2 live-document tests = 9 passed |
