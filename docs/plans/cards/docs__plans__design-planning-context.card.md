# docs/plans/design-planning-context.md — plan card

Source: `docs/plans/design-planning-context.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

canonical_product_spec: /home/alvaro/code/rust/concord/docs/concord-spec-r4.md
- `docs/reviews/page-review/*.md` and every screenshot in that directory.
- `docs/specs/2026-11-18-visual-directions.md`, `docs/specs/2026-11-18-frontend-visual-polish-spec.md`, `docs/specs/2026-11-18-browse-detail-visual-polish-spec.md`, and other dated visual-polish specs.
- `docs/specs/2026-11-21-*` specs whose names describe presentational state.
- The deployed binary is Rust/Axum with server-rendered shell and static assets in the `crates/web` workspace. The README's Go stack description is historical; the Go implementation is archived. Do not plan around the archived tree.
| `docs/concord-spec-r4.md` | 10,249 | Canonical product spec. Historically describes the Go implementation; product model still authoritative, code citations are not. |
| `docs/PLAN-r4.md` | 5,296 | Product milestone plan. |
| `docs/HANDOFF.md` | 11,061 | Engineering state; contains implementation detail and current-state clues. Read for state only if needed. |
| `docs/plans/page-review-ledger.md` | 1,924 | Review state: 39 Done rows, 0 open, 4 deploy blockers. Do not use as design input. |
| `docs/ARCHITECTURE.md` | 920 | System shape. |
| `docs/specs/notification-spec.md` | 1,233 | Notification domain rules, already summarised above. |
| `docs/specs/frontend-spec.md` | 6,447 | Implementation of record for the current web client; contains current-state clues. Skip for design planning. |

## Copy-pasteable code / commands

type: design-context-brief
slug: concord-design-neutral-context
purpose: orient a planning model on product/domain constraints with NO current UI clues
generated: 2026-11-26
words: 2876
hard_cap: 30000
canonical_product_spec: /home/alvaro/code/rust/concord/docs/concord-spec-r4.md
repo: /home/alvaro/code/rust/concord
branch: page-review @ e9fbec7
live_version: concord-rs 0.0.0+065e0a9+vendor

Need something? -> DISCOVER -> adopt / extend / compare existing projects
       |                              |
       | nothing fits, or fits badly  | field reports, complaints
       v                              v
COMPLAIN (real problem) -> FEATURE (outcome) -> SOLUTIONS (ranked, including "adopt X")
                                  |
                    CONSENSUS -> KANBAN -> MERGE QUORUM -> SHIP
                                  |
             released projects feed back into the catalog

## Verification command and expected output

- A route existing is not the same as it being reachable. Navigation and affordances must be verified in a rendered document, never by scanning source. A green test suite cannot see a missing link.
- WCAG 2.1 AA is the floor, not a differentiator. The gate uses axe-core against representative surfaces at 1440px and 390px, under both colour schemes, with a canary violation proving the probe can fail before a clean result is trusted.
- Every claim about the design must be measured in a real browser DOM at both widths and backed by the exact command and output. No invented numbers, no gate lines quoted without a run, no "unknown" reported as zero.
- Changes must be reversible and covered by a targeted test plus before/after re-measurement on the review branch. No deploy from the planning turn.
- Stress-test the direction against the non-negotiables: privacy, empty states, ranking explanation, consent, accessibility.

## RED/GREEN evidence

- A route existing is not the same as it being reachable. Navigation and affordances must be verified in a rendered document, never by scanning source. A green test suite cannot see a missing link.
- Some surfaces failed to distinguish "no data", "not measured", "private" and "not loaded".
