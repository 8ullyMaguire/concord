# docs/specs/port-to-profile-spec.md — plan card

Source: `docs/specs/port-to-profile-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

2026-11-13. The decision record is `code/estate/docs/adr/0011-concord-joins-the-profile.md`;
the executable order is `docs/plans/port-to-profile.md`.
on the reference profile (`~/code/estate/docs/STACK.md` §1). `estate.toml` records the mismatch
   Go service retired and its `reason` deleted from `estate.toml`.
(tunnel repoint, `estate.toml` rows, `reason` deleted, Go tree archived).

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

as a `reason` on the `[site.stack]` row, which is what gate 17 accepts in place of agreement.
   `polaris-core` imported where Concord hand-rolled the equivalent, so gate 19
   (`check-duplication`) and gate 45 (`check-authz`) and gate 46 (`check-ratelimit`) pass for
  gate, not the work.
A port of this size cannot be judged by its own unit tests: a ported test proves the port agrees
4. **Gate.** The slice is done when its subset of the corpus is byte-identical and its Playwright
| S3 | consensus, governance, ledger | consensus calls, positions, objections, close, decision record, audit log | corpus subset + `consensus_*`, `audit_e2e` green; gate 49 |
  `16.15` (main 5432, boards 55442, suki 55440, suki-test 55441). Two options are recorded in the
  run 16 and declare a `[site.stack]` deviation with a reason (the gate's answer). The decision
2. **Do the 88 local accounts get a claim path** (`check-claim`, gate 15) or do they migrate by
   email match on first sign-in? Recommend: the claim path, since gate 15 already asks for it.

## RED/GREEN evidence

   suites are green. The whole corpus is green before the cutover.
Five vertical slices, in this order, each shipped to the live port only when green:
| S1 | projects, documents, board | `/api/v1/projects*`, documents, board columns/cards, project page | corpus subset + `projects_e2e`, `board_e2e`, `pages_e2e` green |
| S2 | ideas, complaints, ranking | features, complaints, links, milestones, roadmap, deps, arenas, rank page | corpus subset + `rank_*`, `milestones_e2e`, `feature_*` green |
| S3 | consensus, governance, ledger | consensus calls, positions, objections, close, decision record, audit log | corpus subset + `consensus_*`, `audit_e2e` green; gate 49 |
| S4 | moderation, inbox, notifications | moderation acts, modlog, notifications, curation queue | corpus subset + `notifications_e2e`, `queue_e2e` green; gates 22, 45 |
  sev bugs excepted; the Go service keeps the SQLite file until the slice is green.
