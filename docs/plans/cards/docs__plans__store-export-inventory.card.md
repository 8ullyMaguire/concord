# docs/plans/store-export-inventory.md — plan card

Source: `docs/plans/store-export-inventory.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

hand-deleted methods are recorded in `docs/REMAINING.md` §27.3–§27.4.
Spec: `docs/specs/store-export-inventory-spec.md`. Every step names its verification command and the
  `bin`, `node_modules`, `frontend/build`; parse each `.go` file; for every `*ast.SelectorExpr`
- `docs/REMAINING.md` §27 with the measured table and every reason; §24.7's three-name list
- `docs/REMAINING.md` header line + §27.7 measured numbers.

## Copy-pasteable code / commands

// The store's exported methods, classified by who can reach them.
//
// §25 and §26 each found a complete store function that nothing in production called, and each
// found it by accident -- by grepping for it while doing something else. reader_coverage_test.go
// closed that hole on the HTTP side (a route with no reader in assets/js fails a test); this is the
// same measurement for the store, because the class of defect is the same and the store is where
// both of them lived.
//
// The classification is by NAME, over the AST:
//   LIVE      -- a call in production code (any non-test .go file under internal/ or cmd/)
//   TEST-ONLY -- a call only from _test.go files: exercised, so it looks alive in every test run,
//                and unreachable by anything a user does. Both §25's and §26's findings are here.
//   UNCALLED  -- no call anywhere.

// storeExports is the inventory. EXEMPT entries carry a reason; the reason is the deliverable --
// "no caller" without a reason is the state this pass exists to end.
var storeExports = map[string]string{
	"GetBoard":     live,      // handles.go:1921, feeds_handlers.go:230
	// ...
}

## Verification command and expected output

**Status:** executed 2026-10-16 (§27). Steps 1–5 landed; the gate's firings and the three
// closed that hole on the HTTP side (a route with no reader in assets/js fails a test); this is the
//   LIVE      -- a call in production code (any non-test .go file under internal/ or cmd/)
//   TEST-ONLY -- a call only from _test.go files: exercised, so it looks alive in every test run,
  name, in a non-test file under `internal/store`. (The receiver type is `*DB` — `d *DB`; a
- `soundness` — the anchors: assert that `GetBoard` is LIVE with a caller in
Verification: `go test ./internal/store/ -run TestStoreExportInventory -v` → prints the table and
// "no caller" without a reason is the state this pass exists to end.
otherwise. The test fails when a measured name is absent from the map, and when a `live` entry has
Verification: `go test ./internal/store/ -run TestStoreExportInventory -count=1` → `ok`.
## Step 3 — prove the gate can fail
Plus one by hand, which is the real case the gate exists for: add an exported method to `board.go`
with no caller, run the test, watch it name the method, delete it. Recorded in the pass notes.
Verification after each: `go build ./... && go test ./internal/store/ -count=1`.
- `make verify && make gates && make e2e` → all exit 0.

## RED/GREEN evidence

| mutant | how it fails |
