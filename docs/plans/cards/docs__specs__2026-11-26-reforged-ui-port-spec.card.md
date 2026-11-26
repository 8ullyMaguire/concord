# docs/specs/2026-11-26-reforged-ui-port-spec.md — plan card

Source: `docs/specs/2026-11-26-reforged-ui-port-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

  (fewer words, browse all, Scout), rendered in `top.rs::search` because `search.js` has
- Files in scope: `crates/web/assets/css/style.css`,
  `crates/web/assets/js/index.js`, `crates/web/assets/js/search.js`,
  `tests/unit/test_reforged_ui_port.py`, and the docs named in the plan.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

- **FR-6 — Evidence.** Each requirement has a source-level test plus a browser DOM
1. `python3 -m unittest tests.unit.test_reforged_ui_port -v` — all new guards pass after
2. Targeted page-review tests for home, search and project overview still pass.

## RED/GREEN evidence

   being observed RED first.
