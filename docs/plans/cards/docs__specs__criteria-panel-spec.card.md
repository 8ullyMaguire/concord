# docs/specs/criteria-panel-spec.md — plan card

Source: `docs/specs/criteria-panel-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

# The criteria page — spec §6.4's comparison table (docs/REMAINING.md §15)
`docs/specs/solutions-panel-spec.md` and `docs/specs/alternatives-panel-spec.md`.
   page reports the recorded ratings (docs/REMAINING.md §23.11).
- A browser suite (`tests/e2e/criteria_e2e.py`, 13 tests) seeds four criteria and

## Copy-pasteable code / commands

criteria 0 · criterion_ratings 0 · criterion_votes 0 · criteria_profiles 0    features 537

POST /api/v1/projects/{slug}/rank/composite      {"weights": {"<criterion_id>": 0.5}}
  -> {"count": N, "results": [{feature_id, score, rank, confidence,
        contributions: [{criterion_id, slug, name, weight, raw, rd, games,
                         normalised, score}]}]}

## Verification command and expected output

   was measured in the tenth pass and this sentence overstated it**: creating and
   not make stuffed input cheaper. The test that used to assert "an anonymous visitor
- `make verify` green; `make e2e` green; `TestEveryAPIFetchPresentsAToken` covers
- A Go gate asserts the page is registered, the template renders the slug, and
  votes **directly in sqlite** (a fixture written through the endpoints under test

## RED/GREEN evidence

- `make verify` green; `make e2e` green; `TestEveryAPIFetchPresentsAToken` covers
