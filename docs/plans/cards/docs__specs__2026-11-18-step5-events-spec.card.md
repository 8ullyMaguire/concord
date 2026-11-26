# docs/specs/2026-11-18-step5-events-spec.md — plan card

Source: `docs/specs/2026-11-18-step5-events-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

`write_audit()` in `crates/app/src/lib.rs` and `feature_writes::add_audit()` are called after the state change,
- `grep -c "create table events" crates/db/sql/*.sql`: `0`.
- `grep -rn "INSERT INTO audit\|audit(" crates/app/src crates/db/src --include="*.rs"` finds hand-written calls in
2. Migration `0003_events.sql` + `migrate.rs` registration + `concord_db::events::append`.
5. Gate, deploy, live probe, docs/handoff/vault updates.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

- `cargo test -p concord-db --test store -- events`: `running 0 tests`, `0 passed; 29 filtered out`.
4. Add a named test for each of the six paths and a negative mutation proof: removing the event write makes the
   path's test fail, not silently pass.
1. `cargo test -p concord-db --test store -- events` → at least 1 passed; 0 failed.
2. A negative mutation removing the event write from `move_card_with_event` makes that test fail; restoring it passes.
4. `cargo test -p concord-app --lib policy` → 7 passed; 0 failed; gate `PASS`, pages `132/132 ok`.
4. Store test proving one event per move, plus RED mutation.
5. Gate, deploy, live probe, docs/handoff/vault updates.

## RED/GREEN evidence

- `cargo test -p concord-db --test store -- events`: `running 0 tests`, `0 passed; 29 filtered out`.
1. `cargo test -p concord-db --test store -- events` → at least 1 passed; 0 failed.
4. `cargo test -p concord-app --lib policy` → 7 passed; 0 failed; gate `PASS`, pages `132/132 ok`.
4. Store test proving one event per move, plus RED mutation.
