# docs/plans/phase3.md — plan card

Source: `docs/plans/phase3.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Implements `docs/specs/phase3-spec.md`. Written 2026-10-03 against commit
**Files:** `tests/e2e/project_panels_e2e.py` **(new)** — *not*
`tests/e2e/e2e_test.py`, as the plan below said. Recorded per ground rule 7.
python3 -m pytest tests/e2e/project_panels_e2e.py -q   # expect 12 passed
Docs: `docs/PLAN-r4.md` gets an **R8 Phase-3 close-out** row; `docs/HANDOFF.md`'s
"not started" list loses whatever S1 closed; `docs/specs/phase3-spec.md` §4 gets a
2. **State it.** Add to `docs/ARCHITECTURE.md`, next to the arena abstraction:
grep -rn 'baseline_entry_id' --include=*.go --include=*.sql . | grep -v _test
`tests/e2e/e2e_test.py`: seed an alternatives arena with two project entries and
python3 -m pytest tests/e2e/e2e_test.py -q
**Files:** `internal/db/migrations/0023_scout_reports.sql` **(new)**
table naming every column (the `0008_project_delete_cascade.sql` lesson: name

## Copy-pasteable code / commands

make verify            # green: vet + 579 tests + build
make gates             # 4 gates, 59/59 mutants killed, 0 survived
make e2e               # 8 harness + 35 site + 38 finder = 81 passed
schema version 22      # 78 tables on the live instance

make verify            # green
make gates             # field_reports.go gate now 16/16, 0 survived
make e2e               # 8 harness + 35 site + 38 finder + 12 panels = 93 passed

cd ~/code/projects/concord
make verify && echo VERIFY_OK

## Verification command and expected output

1. `make verify` green before every commit. Commit small: one step per commit.
   run `go test`, `make verify` or a build while it is running, and never stage
   a file while it runs — see `mutation-gate-discipline`.
4. New domain ⇒ new test file. Every `internal/store/*.go` domain has been
   paired with a test since arenas landed; keep it that way.
make verify            # green: vet + 579 tests + build
make verify            # green
make gates             # field_reports.go gate now 16/16, 0 survived
Verify before starting:
make verify && echo VERIFY_OK
`internal/store/field_reports.go` exist with full AC test coverage, and no
make verify && echo OK
## Step S1.2 — Three page tests, and the private-project test  [DONE]
store, not through HTTP, so a test does not depend on the handler it is
| test | asserts |
| `TestAPrivateProjectDoesNotRenderAnyOfTheThreePanels` | set visibility private, fetch the page as another user, assert none of the seeded values appear in the body |
That last one is the anti-enumeration test and the reason S1's rules put
not be written in S1. It is dropped rather than stubbed: a test named
absent would pass forever and would be a lie about what it covers.
| 403 instead of 404 | the same test, both assertions |

## RED/GREEN evidence

1. `make verify` green before every commit. Commit small: one step per commit.
2. `make gates` must stay green. It rewrites source files per mutant, so never
3. `make e2e` must stay green for anything user-visible. It is four pytest
make verify            # green: vet + 579 tests + build
make e2e               # 8 harness + 35 site + 38 finder = 81 passed
make verify            # green
make e2e               # 8 harness + 35 site + 38 finder + 12 panels = 93 passed
Nine API tests were written instead, and every one is proven by a named mutant
| mutant | killed by |
A first mutant attempt rewrote the guard as `if false`, which orphaned the
`errors` import and failed to BUILD. A build failure is not a RED and proves
python3 -m pytest tests/e2e/project_panels_e2e.py -q   # expect 12 passed
