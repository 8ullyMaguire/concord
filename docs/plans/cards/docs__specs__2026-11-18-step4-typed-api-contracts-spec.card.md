# docs/specs/2026-11-18-step4-typed-api-contracts-spec.md — plan card

Source: `docs/specs/2026-11-18-step4-typed-api-contracts-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Step 3 moved 203 route declarations out of `lib.rs` without changing behaviour. The contract is still
discovered at runtime: 81 `Json<Value>` handlers now live across `crates/app/src/api/*.rs` and one remains in
`lib.rs`; 152 `json!` sites construct responses by hand. The browser client and the parity corpus know the
The roadmap's original count (`82 Json<Value>` in `lib.rs`) is stale after Step 3. Measured on `25dc520`:
`grep -c 'Json<Value>' crates/app/src/lib.rs` → `1`; the API modules hold `81`. The roadmap section is
1. Give the 20 routes recorded in `crates/parity/corpus.json` typed `Serialize + ToSchema` response structs.
2. Emit a checked-in `docs/contracts/openapi.json` from `utoipa` in CI. A generated contract that is never
3. Add `scripts/parity/openapi_diff.py`, the missing verification command named in the roadmap. It fails on a
   version bump recorded in `docs/contracts/VERSION` for any breaking change.
- D-97: the generated document is checked in at `docs/contracts/openapi.json` and compared by a script; CI does
1. `grep -c 'Json<Value>' crates/app/src/api/meta.rs` → `0`.
3. `python3 scripts/parity/openapi_diff.py --base docs/contracts/openapi.json` → `openapi_diff: PASS` with the

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

shape only by example. A field can be dropped and every gate stays green until a reader sees the page.
4. Keep every wire byte and every gate line unchanged. The new types describe the existing contract; they do
- Changing any response shape, status, error text, pagination rule or auth gate.
- Renaming taxonomy tags, health scores, or any other owner-visible data. The visual pass recorded those as data
  already reads, so a wire difference is caught by the existing corpus and gate. Larger list/aggregate routes
2. `cargo test -p concord-app --lib openapi` → at least 1 passed; 0 failed.
3. `python3 scripts/parity/openapi_diff.py --base docs/contracts/openapi.json` → `openapi_diff: PASS` with the
4. Corpus replay: `python3 scripts/parity/replay.py` (or the gate's replay step) reports `0 shape(s) disagreed`;
5. `make gate` → `gate: PASS` and pages `132/132 ok`; CI green on the pushed head.
3. Add `openapi_diff.py` and prove it can go RED on a removed field (mutation gate).

## RED/GREEN evidence

shape only by example. A field can be dropped and every gate stays green until a reader sees the page.
2. `cargo test -p concord-app --lib openapi` → at least 1 passed; 0 failed.
5. `make gate` → `gate: PASS` and pages `132/132 ok`; CI green on the pushed head.
3. Add `openapi_diff.py` and prove it can go RED on a removed field (mutation gate).
