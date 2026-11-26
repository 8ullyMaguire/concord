# docs/specs/arena-verification-spec.md — plan card

Source: `docs/specs/arena-verification-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

still unreachable are in `docs/REMAINING.md` §29.
`docs/concord-spec-r4.md` §5.1 promises:
Browser (`tests/e2e/arena_e2e.py`): the panel's three controls against a live seeded instance — a

## Copy-pasteable code / commands

incremental  entity=0 baseline=true  r=1880.800 rd=242.649 games=2
incremental  entity=3 baseline=false r=1601.024 rd=219.896 games=4
incremental  entity=1 baseline=false r=1584.013 rd=230.510 games=4
incremental  entity=2 baseline=false r=1142.866 rd=208.414 games=6
recomputed   entity=1 baseline=false r=1717.831 rd=219.146 games=1
recomputed   entity=3 baseline=false r=1694.875 rd=216.523 games=1
recomputed   entity=0 baseline=true  r=1500.000 rd=350.000 games=1
recomputed   entity=2 baseline=false r=1142.866 rd=208.414 games=1
order_changed=true    DRIFT entity=1 +133.818   entity=3 +93.851   entity=0 -380.800

## Verification command and expected output

> Anyone can verify a ranking.
outside tests"*). The one test that compares the two paths
The existing test could not see any of this: order is preserved by a uniform shift, and a baseline-less
- **§5.1's "anyone can verify" become reachable**: a **verification** route that replays **without
visibility rules differ and re-deriving them generically is its own pass); `RemoveArenaEntry` (no
8. The verification route needs **no role** — §5.1 says *anyone* can verify. The recompute route writes
| `GET /api/v1/projects/{project_id}/arenas/{arena_id}/votes` | anyone who can read the project | `ListArenaVotes` | §5.2 *"a per-user vote audit view feed appeals"*. No permission gate, like the store's other log reads. |
| `GET /api/v1/projects/{project_id}/arenas/{arena_id}/verification` | anyone who can read the project | `VerifyArenaRatings` (new) | §5.1 *"Anyone can verify a ranking"* — the replay, compared, without writing. |
(the most recent comparisons with their reasons), and **Verify ranking** (the verdict, and — for a
  entity for BOTH paths (this is the test the probe showed failing).

## RED/GREEN evidence

No RED/GREEN evidence was recorded in the source document.
