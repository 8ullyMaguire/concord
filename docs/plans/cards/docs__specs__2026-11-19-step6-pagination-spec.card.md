# docs/specs/2026-11-19-step6-pagination-spec.md — plan card

Source: `docs/specs/2026-11-19-step6-pagination-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

- `scripts/parity/collection_pages.py` does not exist; the roadmap's named gate is absent.
- `list_projects` in `crates/app/src/api/catalog.rs` takes no query and returns every project.
- `list_documents` in `crates/app/src/api/documents.rs` accepts only `fields`, so one project's 11.7 MB of prose is
- D-115: `PageQuery` lives in `crates/app/src/pagination.rs` and is shared by handlers, not reimplemented per route.
1. `python3 scripts/parity/collection_pages.py` → `PASS — N collection routes, 0 without PageQuery`.
2. Add `pagination.rs`, unit tests, and `collection_pages.py` scanner. Run both RED before wiring.
5. Gate, deploy, live probe, docs/vault/handoff.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

- `scripts/parity/collection_pages.py` does not exist; the roadmap's named gate is absent.
3. Every collection route accepts the extractor. The structural gate fails when a handler returning a collection
  each allow entry must name the route and the measured max. The first gate ships with an empty allow list.
1. `python3 scripts/parity/collection_pages.py` → `PASS — N collection routes, 0 without PageQuery`.
2. `cargo test -p concord-app --lib pagination` → at least 3 passed; 0 failed, including default, over-limit and bad
3. `gate: PASS` with `pages: 132/132 ok`.
5. Gate, deploy, live probe, docs/vault/handoff.

## RED/GREEN evidence

2. `cargo test -p concord-app --lib pagination` → at least 3 passed; 0 failed, including default, over-limit and bad
5. Deploy stamped with the new sha; anonymous walk 0 holes; CI green.
2. Add `pagination.rs`, unit tests, and `collection_pages.py` scanner. Run both RED before wiring.
