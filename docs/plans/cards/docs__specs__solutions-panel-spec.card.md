# docs/specs/solutions-panel-spec.md — plan card

Source: `docs/specs/solutions-panel-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

`docs/specs/phase3-spec.md` §4.1 item 3, and closes S1.
The plan's step is S1.3 (see `docs/plans/phase3.md`); Capabilities and Field
| `tests/e2e/project_panels_e2e.py` | browser tests + fixture |
| `docs/specs/phase3-spec.md` | §4.4 gains this panel |
| `docs/KNOWN-ISSUES.md` | the cross-feature leaderboard gap |

## Copy-pasteable code / commands

func (d *DB) ListSolutions(ctx context.Context, featureID int64, limit int) ([]SolutionScore, error)

{
  "project_id": 1,
  "features": [
    {
      "feature_id": 7,
      "feature_title": "...",
      "solutions": [ ...SolutionScore... ],
      "shown": 3,
      "omitted": 0
    }
  ],
  "features_with_solutions": 1,
  "features_without": 2
}

## Verification command and expected output

Decisions, each of which a test must be able to fail:
   automatically; this route is a new consumer of it, and there is a test that a
- `make verify`, `make gates`, `make e2e` green.

## RED/GREEN evidence

- `make verify`, `make gates`, `make e2e` green.
