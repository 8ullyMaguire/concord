# docs/plans/finder.md — plan card

Source: `docs/plans/finder.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Derived from `docs/specs/finder-spec.md`. Every symbol referenced below was
**Files:** `internal/db/migrations/0021_capabilities.sql` (new)
Follows `0015_tag_taxonomy_quorum.sql`'s style: a comment stating *why* each
**Files:** `internal/db/migrations/0022_field_reports.sql` (new),
**Files:** `docs/PLAN-r4.md` (edit), `docs/HANDOFF.md` (edit), `docs/specs/finder-spec.md` (edit if reality differed)

## Copy-pasteable code / commands

cd ~/code/projects/concord
make verify                      # expect: vet/test/build all clean
sqlite3 ~/.local/share/concord/concord.db "select count(*) from schema_migrations"
# on thinkcentre: expect 20

go test ./internal/db/... && echo OK
# expect: OK — migrate_test's per-version table must be extended, see below

grep -n "0020\|wantVersions\|expectedVersions\|len(versions)" internal/db/migrate_test.go

## Verification command and expected output

expected information gain over the candidate set, and the live catalog holds
Measured 2026-10-03 against thinkcentre: `make verify` green, schema **20**,
Verify before starting:
make verify                      # expect: vet/test/build all clean
go test ./internal/db/... && echo OK
**Trap to avoid:** `internal/db/migrate_test.go` enumerates expected versions.
Adding `0021` without updating that list makes a test fail for a reason that is
ssh thinkcentre 'cp ~/.local/share/concord/concord.db /tmp/cap-test.db'
ssh thinkcentre 'sqlite3 /tmp/cap-test.db "select count(*) from sqlite_master where type=(char(116,97,98,108,101)) and name=(char(105,110,100,101,120));"'
| test | asserts |
| `TestAssertingTheSameCapabilityTwiceUpdatesRatherThanDuplicates` | second assert → 1 row |
go test ./internal/store/ -run 'Capabilit|Assert' -v 2>&1 | tail -30
| test | asserts |
go test ./internal/store/ -run 'FieldReport' -v 2>&1 | tail -30
go test ./internal/store/ -run 'Seed' -v
# expect: a test asserting at least 3 categories and at least one capability
`unknown`, and applies `UnknownPenalty`. The test that matters:
| test | asserts |
| `TestArenaStandingIsComputedNotConstant` | **the honest-telemetry test.** Two candidates with different `ArenaR` rank differently. A hardcoded `0` for every candidate passes every other test in this file. |
"hardcoded zero". A test that passes for two different reasons is passing for one

## RED/GREEN evidence

Measured 2026-10-03 against thinkcentre: `make verify` green, schema **20**,
make verify                     # must be green before anything else
A green suite is necessary, not sufficient: the browser drive and the live curl
