# docs/specs/2026-11-19-step7-domain-spec.md — plan card

Source: `docs/specs/2026-11-19-step7-domain-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

- `crates/domain/src/lib.rs` is one doc-comment line; `cargo test -p concord-domain --lib` → `running 0 tests`.
- `grep -rn "sqlx::query" crates/db/src --include="*.rs" | wc -l` → `561`; the store owns the rules as SQL strings.
  `api/project_lifecycle.rs`. Neither can be tested without a database or an HTTP handler.
5. Gate, deploy, live probe, docs/vault/handoff.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

- `crates/domain/src/lib.rs` is one doc-comment line; `cargo test -p concord-domain --lib` → `running 0 tests`.
3. Keep `concord-domain` free of `sqlx` (`cargo tree | grep -c sqlx` remains 0) and prove it in the gate.
1. `cargo test -p concord-domain --lib`: at least 3 rule tests, 0 failed, with explicit case counts in the log.
4. Store/handler code calls the domain functions; a mutation replacing a call with a stale copy makes a targeted test
5. Gate `PASS`, `pages: 132/132 ok`, stamped deploy, CI green.
4. Add the no-sqlx assertion to the gate.
5. Gate, deploy, live probe, docs/vault/handoff.

## RED/GREEN evidence

1. `cargo test -p concord-domain --lib`: at least 3 rule tests, 0 failed, with explicit case counts in the log.
5. Gate `PASS`, `pages: 132/132 ok`, stamped deploy, CI green.
2. Domain functions and exhaustive tests; RED baseline first.
