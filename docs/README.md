# Concord — developer docs

Uniform entry points. Repo-specific documents stay where they are; this index tells a cold implementer which file wins. Counts below were read from the tree on 2026-11-26.

- `docs/STATUS.md` — the single current-state pointer.
- `docs/FEATURE-LEDGER.md` — count tables derived from the feature CSV.
- `docs/architecture.md` — runtime processes, ports, data stores, module boundaries, deploy chain.
- `docs/plans/README.md` — execution-ready cards; exact paths, commands, expected output, RED/GREEN evidence where present.
- `docs/DECISIONS.md` — refusals and the decision register.

## Inventory

- `docs/` (19): `ARCHITECTURE.md`, `FEATURE-LEDGER.md`, `FEATURES.csv`, `FEATURES.md`, `GOAL_PROMPT.md`, `HANDOFF.md`, `IDEAS.md`, `KNOWN-ISSUES.md`, `PLAN-guest.md`, `PLAN-r4.md`, `PLAN.md`, `PREMISE.md`, `QUESTIONS.md`, `REMAINING.md`, `ROADMAP-guest-trust-governance.md`, `STATUS.md`, `architecture.md`, `concord-spec-r4.md`, `concord-spec.md`.
- `docs/adr/` (7): `0012-the-api-is-a-designed-surface.md`, `0013-the-estate-crates-are-vendored.md`, `0014-the-app-layer-is-split-by-surface.md`, `0015-a-route-declares-who-may-call-it.md`, `0016-a-csp-that-refuses-something.md`, `0017-a-login-has-a-budget.md`, `0018-home-page-overview.md`.
- `docs/archive/brainstorm/` (2): `IDEAS.md`, `README.md`.
- `docs/contracts/` (1): `openapi.json`.
- `docs/evidence/` (2): `2026-11-21-axe-report.json`, `2026-11-21-signed-in-visual.json`.
- `docs/plans/` (28): `2026-11-26-reforged-ui-port.md`, `arena-verification.md`, `arena-weight.md`, `audit-log.md`, `complaint-links.md`, `completion-pass.md`, `consensus-page.md`, `contribution-feed.md`, `curation-queue.md`, `design-planning-context.md`, `feeds.md`, `field-reports-write.md`, `finder.md`, `idea-intake-and-milestones.md`, `instance-statistics.md`, `membership-and-voting.md`, `milestone-consensus.md`, `moderation.md`, `notifications.md`, `page-review-goal-prompt.md`, `page-review-ledger.md`, `phase3.md`, `port-context.md`, `port-to-profile.md`, `post-port-roadmap.md`, `refactor-roadmap.md`, `store-export-inventory.md`, `strategic-themes.md`.
- `docs/prompts/` (1): `continue.md`.
- `docs/reviews/` (2): `2026-11-14-from-scratch-review.md`, `2026-11-15-implementation-critique.md`.
- `docs/reviews/page-review/` (190 files; retained unchanged). Examples: `01-home-1440-banner.png`, `01-home-1440.png`, `01-home-390-banner.png`, `01-home-390.png`, `01-home.md`, `02-login-1440.png`, `02-login-390.png`, `02-login.md`, `03-register-1440.png`, `03-register-390.png`, `03-register.md`, `04-notifications-1440.png`; full listing: `find {g} -type f`.
- `docs/specs/` (50 files; retained unchanged). Examples: `2026-11-18-browse-detail-visual-polish-spec.md`, `2026-11-18-frontend-visual-polish-spec.md`, `2026-11-18-step4-typed-api-contracts-spec.md`, `2026-11-18-step5-events-spec.md`, `2026-11-18-visual-directions.md`, `2026-11-19-step6-pagination-spec.md`, `2026-11-19-step7-domain-spec.md`, `2026-11-19-step8-corpses-spec.md`, `2026-11-19-step9-e2e-ratchet-spec.md`, `2026-11-20-site-review-repairs.md`, `2026-11-21-axe-a11y-gate.md`, `2026-11-21-board-list-navigation.md`; full listing: `find {g} -type f`.

The estate-wide matrix is read-only at `estate/docs/reviews/estate-docs-uniformity-matrix.md`; group-B working copies live outside the repository.
