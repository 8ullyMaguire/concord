---
title: "2026-11-26 — Reforged UI port spec"
type: spec
status: shipped
date: 2026-11-26
---

# Reforged UI port — what and why

## Decision

Port the **decision-first UI/IA patterns** from the greenfield skeleton into the current
server-rendered Rust/Axum Concord. Do not rewrite the site in React and do not copy the
skeleton wholesale. The current app owns the data, the routes, the permissions and the
tests; the skeleton owns a better way to present a decision.

## Evidence

Measured side by side on 2026-11-26, full report at
`/home/alvaro/site-audits/concord-2026-11-26/comparison-report.md`:

| measure | skeleton | current build |
|---|---:|---:|
| weighted UI/UX score | 7.8 / 10 | 5.2 / 10 |
| project page scroll height @1440 | 3,872px | 69,163px |
| mobile home scroll height @390 | 6,351px | 10,594px |
| search main text length | 4,676 chars | 127 chars on zero results |
| contrast failures on home | 15 light / 5 dark | 0 |
| small targets (<44px), project @1440 | 15 | 97 |

The skeleton wins because it answers “is this for me?”, states what it does not know,
explains search results, and makes comparison a fixed-schema decision. It loses on
contrast hygiene and has real defects (mobile header wrap, global compare tray); those
must not be ported.

## Goals

- **FR-1 — Decision brief on project pages.** Every `/projects/{slug}` overview gains a
  server-rendered block with `What it is`, `Best for` and `What this page does not know`,
  built in `project_overview` from the same `Project` row that renders the header. A long
  unpunctuated description is marked truncated; missing values read `Not stated`; nothing
  is invented and nothing depends on JavaScript.
- **FR-2 — Search recovery and explanation.** Zero-result search gains recovery actions
  (fewer words, browse all, Scout), rendered in `top.rs::search` because `search.js` has
  no mount points in the current shell. Result rows gain a `MATCHES` line only when query
  terms actually occur in visible row text.
- **FR-3 — Reforged visual tokens.** Additive CSS tokens for warm paper, near-black ink,
  vermilion accent, serif headings and mono metadata, applied to the chrome and the new
  decision blocks without removing the existing palette.
- **FR-4 — Mobile header repair.** At <=700px the header is one horizontally scrollable
  nav row with 44px targets; no duplicate search input, no logo/wordmark overlap.
- **FR-5 — Preservation.** All 39 reviewed routes, nav destinations, tabs, assets and
  session hooks remain. No new JS file is added; behaviour lives in `index.js` (global)
  and `search.js` (search page), with CSS in `style.css`.
- **FR-6 — Evidence.** Each requirement has a source-level test plus a browser DOM
  measurement. Unknown values are written `Not stated`, never zero.

## Non-goals

- No React/Vite/TypeScript rewrite, no bundler and no SPA.
- No new `/compare` route. The current source has no compare handler (`grep` found none),
  so the fixed-schema compare table is documented as future work, not faked.
- No star ratings, no invented health/score numbers, no “winner badge”.
- No deploy and no edits to the live site or the `port-rust` branch.
- No wholesale colour replacement: the existing palette stays available; new tokens are
  scoped and additive so existing pages keep their verified contrast.
- No port of the skeleton's known defects: sticky compare tray across routes, repeated
  alternative copy, 10px metadata text, wrapped mobile header search.

## Compatibility surface

- Branch: `page-review`, from `e9fbec7` + `86292fb`.
- Files in scope: `crates/web/assets/css/style.css`, `crates/web/assets/js/index.js`,
  `crates/web/src/lib.rs`, `crates/web/src/top.rs`,
  `tests/unit/test_reforged_ui_port.py`, and the docs named in the plan. `search.js` was
  patched and deliberately reverted: it has no mount points in the current shell.
- Rust handlers changed (`project_overview`, `search`); assets are embedded in the binary.
  Two deploys were performed later under explicit user authorization, serving `f3c7ecc`.
- The page-review ledger is now Done 1–44, 0 open, 0 blocked; the port stayed a
  post-review change, not a re-opened row.

## Success criteria

1. `python3 -m unittest tests.unit.test_reforged_ui_port -v` — all new guards pass after
   being observed RED first.
2. Targeted page-review tests for home, search and project overview still pass.
3. Browser DOM probe at 1440 and 390: decision brief present on project overview,
   zero-result recovery present on search, header overflow 0, no new `innerHTML`, and no
   text with computed contrast under 4.5:1 in the new blocks.
4. `git status --short` clean at the end of the implementation turn; two later deploys were performed under explicit authorization and are recorded in `docs/HANDOFF.md`.

## Slice 2 — chrome ownership (2026-11-26)

- **FR-7 — Paper owns the chrome.** `.site-header`, `.cookie-notice`, `.hero` and
  `.section-title` use `--rf-paper`, `--rf-ink`, `--rf-rule` and `--rf-accent`. The cool
  gradient hero, pastel SaaS icon chips and indigo brand tile are overridden by the same
  additive layer that already paints the decision brief; no old rule is deleted, so the
  verified palette stays reachable for surfaces outside this slice.
- **FR-8 — Measured handoff.** Before the change at 1440 and 390: header
  `rgba(255,255,255,.95)`, cookie `rgb(248,250,252)`, hero gradient
  `linear-gradient(135deg,#e0e7ff,#fff,#fce7f3)`, hero title `system-ui`, section title
  `system-ui`, icon chip `rgb(238,242,255)/rgb(79,70,229)`. The green field-guide target is
  paper/ink/rust with serif headings and mono eyebrows. Unknown contrast is never assumed.

## Slice 2 — decision depth

- **FR-9 — A decision, not three labels.** The project brief grows to `Choose this if`,
  `Avoid this if`, `Basis`, `Per-claim evidence` and `Biggest unknown`. Every line is derived
  from a field already on `Project` (`description`, `stage`, `stage_because`, `license`,
  `governance_model`, `visibility`, `intake_mode`, `health_score`,
  `newcomer_response_hours`, `newcomer_sample`, `updated_at`); absent or unmeasured fields
  stay `Not stated` / `unmeasured`. No pricing, audience or alternatives are invented.
- **FR-10 — Evidence is attributable.** A claim about health, newcomer response or stage
  names the source column in the rendered sentence, so a reader can see which part of the
  decision is measured and which part is a declaration.

## Slice 2 — compare

- **FR-11 — Fixed schema, route-scoped state.** `/compare?projects=a,b` compares at most four
  readable projects on named fields only (stage, governance, visibility, licence, health,
  newcomer response, evidence freshness). The selection tray lives on this route and is
  driven by the URL; no global localStorage or client router is added.
- **FR-12 — Constraint and flip condition are printed.** The page says pricing, alternatives
  and audience fit are not measured, and derives a flip condition from the stated fields.
  Unmeasured health and absent licence stay `unmeasured` / `Not stated`.

## Slice 2 — search

- **FR-13 — Rows carry rank and evidence.** Each result shows its position in the server's current sort and an `EVIDENCE` line built only from fields on the row: stage, governance, licence and health (or `unmeasured`). `MATCHES` still names only typed terms visibly present in name and description.
- **FR-14 — Empty states differ.** A typed query with no hits offers fewer words, all projects and Scout; an empty catalogue says no projects are visible yet rather than pretending a search failed.

## Slice 2 — empty states

- **FR-15 — One voice for absence.** A shared `empty` module supplies copy and a link block for no selection, no comparison, no search hits, an empty catalogue and the lists page. Every action is a real link at 44px; none invents a result.
- **Decision:** the Rust app has no vault route. The shared copy is available for one later, but no vault page is invented in this slice.

## Rejected alternatives

- **Full React rewrite** — would discard the working Rust backend and 39 reviewed rows to
  gain a visual system that ports in CSS and two vanilla scripts.
- **Pixel-copy of the skeleton** — would import its unresolved defects (contrast, mobile
  header, global compare tray) along with the good ideas.
- **Add compare in this slice** — the handler does not exist; adding a route, schema and
  selection state is a separate feature with its own spec, not a UI port.
