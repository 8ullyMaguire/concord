# docs/specs/phase3-spec.md — plan card

Source: `docs/specs/phase3-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

does not restate what is already built; `docs/concord-spec-r4.md` is the
contract, `docs/PLAN-r4.md` is the milestone list, and this file is the gap
first. `docs/PLAN-r4.md` had said for weeks that R4 was "partial" and that
`0019_solution_consensus_calls.sql` states the decision in its own header
`grep -rn 'scout_reports' internal/db/migrations/` returns 0 across 22
  (`docs/specs/finder-spec.md` §2.4); the page must not flatten it to `no`.
| stack-file parsing (`Cargo.toml`, `package.json`) | a parser per ecosystem; the free-text path exercises the same downstream |
- **`docs/concord-spec.md` is two revisions stale** (KNOWN-ISSUES §"docs/

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

creates one**. The only three `EnsureArena` callers in non-test code are
Page first is also strictly cheaper to verify: httptest plus Playwright against
- A Playwright test driving `/projects/{slug}` against a seeded fixture with
- `make verify` green.
tests assert the JSON, `project_panels_script_test.go` asserts the script, and
questions and merging them produced three wrong assertions in a row, and a test
  is the test that fails if S2 quietly reuses the feature arena.
- A mutation gate over the new code, with the "own vote" and "no baseline"
  test, the same shape as `TestArenaStandingIsComputedNotConstant`: with today's
  would classify everything `avoid` and pass a test asserting "at least one
- A Scout page and a Playwright test driving it end to end.

## RED/GREEN evidence

- `make verify` green.
- **A failed fetch and an empty panel are different states** and render
