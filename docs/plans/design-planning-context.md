# Concord — design-planning context (design-neutral)

```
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
```

## What this is

Concord is a complaint-driven, consensus-based forge combined with a public discovery catalog. This brief exists to let a model plan a *new* design without anchoring on anything currently shipped: no current layout, palette, typography, component set, navigation arrangement, screenshot, or existing visual specification is included or endorsed.

Treat every design decision as open. Do not ask to "improve the existing UI" and do not infer conventions from the repository. Work from the product rules, data model, constraints, and open questions below.

## Ground rule for the reader

The following are deliberately excluded. Reading them would contaminate a fresh design with the current solution:

- `docs/reviews/page-review/*.md` and every screenshot in that directory.
- `docs/specs/2026-11-18-visual-directions.md`, `docs/specs/2026-11-18-frontend-visual-polish-spec.md`, `docs/specs/2026-11-18-browse-detail-visual-polish-spec.md`, and other dated visual-polish specs.
- `docs/specs/2026-11-21-*` specs whose names describe presentational state.
- The live site, unless the owner explicitly asks for a comparison after a new direction is chosen.

You may read canonical product/domain specs listed in the document map if a rule below is unclear, but do not copy their implementation details into a design direction.

## Product thesis

Open source has two unsolved problems: deciding what to build next, and knowing what already exists. Roadmaps are opaque, requests are noisy, maintainers burn out; separately, people reinvent projects they never found, adopt abandoned ones, and cannot compare options honestly.

Concord answers both with structured community judgment made transparent. Discovery is the wedge; governance is the moat. The loop is:

```
Need something? -> DISCOVER -> adopt / extend / compare existing projects
       |                              |
       | nothing fits, or fits badly  | field reports, complaints
       v                              v
COMPLAIN (real problem) -> FEATURE (outcome) -> SOLUTIONS (ranked, including "adopt X")
                                  |
                    CONSENSUS -> KANBAN -> MERGE QUORUM -> SHIP
                                  |
             released projects feed back into the catalog
```

Discovery works on day one for public projects. Governance tooling attracts projects that want to run decisions inside Concord.

## Principles that constrain any design

1. Complaints over feature requests: work traces back to validated pain.
2. Everything competes pairwise: features, solutions, list entries, request answers, alternatives.
3. Rank informs, consensus decides: rankings set the agenda and fallback order, never replace a consent process.
4. Consensus, not unanimity: the bar is no unresolved principled objection; silence cannot decide.
5. Transparent algorithms: every score has a "why this rank?" breakdown, recomputable from a public vote log.
6. Reputation is earned: weight comes from contribution and decays; never bought; bots have none.
7. Collective by default: collaborators steer; maintainers do housekeeping and safety.
8. Admin-light: instance admins run the platform and hold no content authority.
9. Discovery is first-class: finding the right existing project matters as much as managing your own.
10. Explain every recommendation: users can see, tune, or turn off personalization.
11. Kanban limits work: WIP limits protect people.
12. Fork-friendly, federated, exportable: leaving must always be possible.
13. Machines assist, humans decide: AI features are labeled, reproducible, opt-out; agents never vote or confirm.

## Who uses it and what they are trying to do

- **Visitor evaluating software:** find relevant projects, compare alternatives, see maintenance health and evidence, decide adopt vs build.
- **Contributor with a problem:** file a structured complaint, see whether it is validated, follow what is being done.
- **Collaborator proposing work:** state a feature as an outcome, propose competing solutions, argue for one including "adopt an existing project".
- **Voter/ranker:** make pairwise comparisons; see why a thing is ranked where it is.
- **Consensus participant:** consent, stand aside, abstain, or block on a specific solution; know the quorum and the unresolved objections.
- **Maintainer/moderator:** housekeeping, safety, emergency hold; actions logged and reviewable.
- **Instance admin:** run the platform, not the content.

A new design should make these jobs legible without requiring the reader to learn the vocabulary first.

## Domain model

| Object | Meaning |
|---|---|
| Project | Catalogued software project. Trust tiers: indexed (metadata only), claimed (owners verified), native (governance, board, charter). |
| Complaint | Structured problem report: who is hurt, how often, what the workaround costs. |
| Feature | Desired outcome tied to validated complaints, with acceptance criteria. States what and why, never how. |
| Solution | Concrete approach to a feature. Competes in that feature's arena. One solution is always the `do-nothing` / documented-workaround baseline. |
| Arena | Scoped set of competitors ranked pairwise. Used for features, solutions, list entries, request answers, alternatives. |
| Consensus call | Formal decision on one specific solution. |
| Board | Phase-gated kanban execution of selected solutions. |
| Tag | Namespaced hierarchical label with aliases; primary discovery facet. |
| Capability | Structured evidence-backed claim about a project (e.g. `wip-limits: yes`). |
| Field report | Structured "I used X for Y, here is what happened" record. |
| List | Curated ranked arena of entries; replaces static awesome-lists. |
| Request | Natural-language "what fits my need?" answered by ranked project references. |
| Idea | Lightweight proposal for something absent or inadequate; convertible into complaint/feature or upstream feedback. |
| Use case | Structured job-to-be-done that scopes how projects are ranked against each other. |
| Scout report | Generated build-vs-adopt analysis for an idea or stack. |
| Document | Markdown document registered to a project, rendered from a restricted safe subset. |
| Notification | Private record of a decision about the reader's own contribution. |
| Audit log | Public, append-only record of actions. |

Solution types: `build-new`, `extend-existing`, `integrate-external`, `config-or-docs-only`, `workaround`, `do-nothing`.

## What a request actually does

### Discovery

- Search across a catalog of projects, features, complaints, documents and tags.
- Scout a new idea: produce a build-vs-adopt analysis instead of assuming a greenfield build.
- Compare alternatives and complements; rank by a stated use case, not raw popularity.
- Read capability claims and field reports with their evidence.
- See maintenance health only where a score was actually measured; unmeasured means "no measurement", never zero.
- Ask a natural-language request and get ranked project references with reasons.
- Contribute feed answers "where can I contribute?" from real capability and maintenance signals.
- Public statistics report decision velocity only from rows that can be distinguished from seeded imports; a batch import is not a contribution trend.

### Decide

- File a complaint with structure, not a free-text idea dump.
- Link validated complaints to a feature; every feature carries a `do-nothing` baseline.
- Propose solutions and rank them pairwise in one shared arena engine.
- Show a "why this rank?" breakdown for every score.
- Move a ranked solution into a formal consensus call; silence cannot decide; stand-aside does not count against consent.
- Maintainers hold an emergency hold, not an override of a valid block.
- Execute selected solutions on a phase-gated board with WIP limits.
- Merge requires quorum; ship state follows an approved merge or an explicitly recorded out-of-band decision.
- Audit and documents make the decision trail readable later.

### Curate and community

- Lists, requests, alternatives, use cases and ideas are ranked objects, not files.
- Roles: contributor, collaborator, maintainer, moderator, admin-light instance operator.
- Trust level is per user and separate from project role; joining a project must not change an account's trust.
- Taxonomy changes are decided by quorum, not by maintainer fiat.
- Moderation is visible in an audit log; the affected author is told directly.

## Non-negotiable domain rules

- **Notifications:** only two kinds — `feature_removed` and `complaint_rejected`. No email, no preferences, no digests, no deletion, no notifications for votes/comments/rank changes. Self-scoped to the reader; another person's id answers the same refusal as a nonexistent id. The notification and the decision are written in one transaction. Reading does not mark read; an explicit control does. An empty inbox is a true statement about a quiet instance, not a broken feature. Zero unread is rendered as absence, not a "0" marker.
- **Consent:** two first-party cookies only; no ads, analytics or third parties. Interactions are refused until the notice is accepted. Guests and signed-in accounts follow the same rule. The notice must name exactly what is stored.
- **Ranking:** no opaque feeds. Any personalized ranking must be explainable, tunable and opt-out. Agents never vote.
- **Moderation transparency:** the modlog is public; the author's notice is private and carries what happened, which project, who decided, when, and the reason.
- **Privacy:** a private or protected project is a refusal to a stranger, not a successful page whose panels fail. Error surfaces must never leak a slug the caller may not read.
- **Documents:** raw HTML from contributed markdown is escaped; images are inert and make no network request; URL schemes use an allowlist, never a blocklist.
- **Export/fork:** leaving the instance must always be possible.

## Data and state constraints

- Server-rendered authorization state and client-side session state must agree. A reader must never receive an identity indicator that says one thing and a body that applies another rule. Design a single source of truth for "who is this reader".
- A route existing is not the same as it being reachable. Navigation and affordances must be verified in a rendered document, never by scanning source. A green test suite cannot see a missing link.
- Unknown is never zero. Unmeasured health, zero votes, empty inbox and absent data are distinct states and must be distinguishable.
- Numbers must be recomputable. A statistic whose input cannot be distinguished from a seeded import must not be published as a trend.
- Document rendering must survive large inputs without locking the browser; reserve layout space rather than hiding elements that an observer needs.
- Every score needs a recomputable explanation from the public vote log.

## Engineering constraints

- The deployed binary is Rust/Axum with server-rendered shell and static assets in the `crates/web` workspace. The README's Go stack description is historical; the Go implementation is archived. Do not plan around the archived tree.
- The checkout that produced the current branch is `/home/alvaro/code/rust/concord` on `page-review` at `e9fbec7`. This host cannot compile the Rust target (glibc mismatch); builds and deploys happen on thinkcentre. No deploy is part of a design-planning turn.
- The live host serves `concord-rs 0.0.0+065e0a9+vendor`, which is older than the branch. Several fixes exist in source but not in the deployed binary. Any evaluation of a new design must happen after a build containing the new direction is deployed; otherwise the observation is of stale behaviour.
- The completed route review has 39 Done rows, 0 open rows and 4 deploy blockers recorded by owner. That state is a process fact, not a design prescription.

## Accessibility and verification requirements for any new design

- WCAG 2.1 AA is the floor, not a differentiator. The gate uses axe-core against representative surfaces at 1440px and 390px, under both colour schemes, with a canary violation proving the probe can fail before a clean result is trusted.
- Interactive controls need at least a 44px target. This is a requirement; it says nothing about how controls should look.
- No horizontal document overflow at either width. A wide data surface may scroll inside its own container, but the document must not.
- Every claim about the design must be measured in a real browser DOM at both widths and backed by the exact command and output. No invented numbers, no gate lines quoted without a run, no "unknown" reported as zero.
- Changes must be reversible and covered by a targeted test plus before/after re-measurement on the review branch. No deploy from the planning turn.

## What the completed review contributes to a new design

The route-by-route review is finished and its per-screen reports are deliberately not part of this brief. Its useful contribution is the class of problem it found, stated without describing any current screen:

- Some surfaces failed to distinguish "no data", "not measured", "private" and "not loaded".
- Some interactive controls fell below the minimum target size.
- Session-derived identity and server-derived authorization could disagree, producing a state where the two halves of a surface told different stories.
- Several fixes are already on the branch but absent from the live binary, so visual judgement made against the live host is judgement of a stale build.

Do not treat any of this as a visual brief. It is a list of requirements to satisfy, not a description of what to preserve.

## Open decisions for the planner

These are the decisions worth spending a frontier model's attention on. They are deliberately phrased without any current-state hint:

1. **Information architecture.** What are the three or four top-level jobs, and what belongs under each? Discovery and governance are both first-class; how are they held in tension?
2. **Signed-in vs anonymous.** What changes when a reader has an identity, and what stays public? What is the first useful thing a returning contributor sees?
3. **Navigation model.** How are top-level destinations, project-scoped work, identity and private state exposed without crowding or hiding?
4. **Ranking legibility.** How is a pairwise score, its vote log and its "why this rank?" explanation shown without burying the decision?
5. **Consent process.** How is a formal consensus call represented so objections, stand-asides, quorum and the emergency hold are all legible?
6. **Board and WIP limits.** How is a phase-gated board made comprehensible to someone who has never used one, without losing the limits that protect people?
7. **Empty and unmeasured states.** How are "nothing has happened", "nothing has been measured" and "you may not see this" kept distinct?
8. **Privacy boundaries.** How does a private project, a private notification and a public audit entry feel different without leaking existence?
9. **Trust and roles.** How does a reader understand who may do what here, given trust level and project role are separate?
10. **Onboarding.** What is the shortest path from "visitor" to "filed a valid complaint" and from "visitor" to "made a useful pairwise comparison"?
11. **Document reading.** How are long contributed documents made readable and safe without trusting their markup?
12. **Visual system.** What token set, density, type scale and motion rules follow from these jobs? Derive them; do not import an existing palette.

## Success criteria for a design direction

- A reviewer can name the top-level jobs without being told.
- A reader can tell measured from unmeasured, private from empty, and rank from decision.
- The same design works at desktop and phone widths with no document overflow and 44px minimum targets.
- Every score and recommendation has a visible explanation path.
- A new contributor can reach a first meaningful action without learning governance vocabulary first.
- The direction can be implemented as scoped, reversible changes with targeted tests and measured before/after evidence.
- Nothing in the direction depends on the current site's appearance, because the planner never saw it.

## Non-goals for this brief

- No critique of the existing interface.
- No incremental tweak list, no "keep what works", no preservation of existing conventions.
- No screenshots, colour values, component inventory, route inventory or current copy.
- No implementation plan for the current codebase; that belongs after a direction is chosen and deployed.
- No claim that a design is validated until a real browser measurement exists under a build that contains it.

## Document map (word counts, measured with whitespace splitting)

| Document | Words | Use |
|---|---:|---|
| `docs/concord-spec-r4.md` | 10,249 | Canonical product spec. Historically describes the Go implementation; product model still authoritative, code citations are not. |
| `docs/PLAN-r4.md` | 5,296 | Product milestone plan. |
| `docs/HANDOFF.md` | 11,061 | Engineering state; contains implementation detail and current-state clues. Read for state only if needed. |
| `docs/plans/page-review-ledger.md` | 1,924 | Review state: 39 Done rows, 0 open, 4 deploy blockers. Do not use as design input. |
| `README.md` | 904 | Historical Go stack description; superseded by the Rust implementation. |
| `docs/ARCHITECTURE.md` | 920 | System shape. |
| `docs/specs/notification-spec.md` | 1,233 | Notification domain rules, already summarised above. |
| `docs/specs/frontend-spec.md` | 6,447 | Implementation of record for the current web client; contains current-state clues. Skip for design planning. |
| `docs/specs/membership-and-voting.md` | 1,619 | Role and voting rules. |
| `docs/specs/milestone-consensus-spec.md` | 1,213 | Consensus and milestone rules. |
| `docs/specs/guest-interactions-spec.md` | 2,933 | Guest action and consent rules. |

Canonical document if only one is read: `docs/concord-spec-r4.md`. This brief is the design-neutral entry point; the canonical spec is the depth source for product rules.

## Where a chatbot can add value

- Choose between two or three design directions using the open decisions above, with explicit tradeoffs and a recommendation.
- Produce a one-screen information architecture and a visual token system derived from the product principles.
- Name the three surfaces that should be designed first and what evidence would prove each works.
- Stress-test the direction against the non-negotiables: privacy, empty states, ranking explanation, consent, accessibility.

Do not ask it to describe, preserve or incrementally improve anything currently shipped.
