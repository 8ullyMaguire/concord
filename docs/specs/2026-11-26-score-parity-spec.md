# Spec: 2026-11-26 — score parity for the shipped Concord UI

Status: planned

## Problem

Slice 2 shipped and deployed (`5e3ef21`), but the served build scores 5.8/10 against the Reforged skeleton's 7.3/10 under the fixed weighting in `/home/alvaro/site-audits/concord-2026-11-26/comparison-report-final.md`. The remaining gap is not a deployment gap: it is decision content, information architecture, and a small set of legacy visual tokens.

## Goals

- G1: raise the served build to at least 7.3/10 using the same weights and the same canary-validated probe.
- G2: improve decision support from 5.0 toward 8.0 by deriving choose/avoid language from fields the server actually has, aligning compare values row-by-row, and explaining search rank/health.
- G3: improve first-run comprehension from 6.0 toward 8.0 by humanizing raw enum values, marking truncated descriptions, and adding descriptions/snippets to search rows.
- G4: finish the visual migration: ink nav links, warm card surfaces, rust eyebrows, one secondary-button language.
- G5: keep contrast failures at 0 and overflow at 0 at 1440/390 on every measured route.

## Non-goals

- No invented audience, pricing, alternatives, choose/avoid facts, or curated mock data.
- No React/Vite production rewrite, no new compare client state, no global tray.
- No new database schema or live-data seeding; all new copy must be derived from existing `Project`/`ProjectHit` fields.
- No rewriting the greenfield skeleton or changing the fixed score weights.
- No deploy until the parity work is committed and the user's "continue until score parity" instruction is treated as deploy authorization for the final verification.

## Constraints

- Work on `page-review` only.
- Spec/plan before code; RED before GREEN; targeted test file plus `cargo check -p concord-web` for Rust changes; light doc gates once at the end.
- Unknown stays `Not stated` / `unmeasured`. A derived reading must be labelled as derived from a stated field.
- Screenshots alone never close a row; DOM measurement and canary validation are required.

## Requirements

- FR-1 — `project_overview` derives choose/avoid guidance from `stage` and `stage_because` when description alone has no "for" clause; the line says it is a reading of the stated stage. Never invents maintainer intent.
- FR-2 — Raw enum values (`complaint_first`, `maintainer_led`) are humanized in the brief, compare and search evidence.
- FR-3 — A long, unpunctuated project description is visibly marked with `…`; no stored data is changed.
- FR-4 — `/compare` renders an aligned table (one field per row, one column per project), marks differing values, and offers a server-rendered `datalist` of known slugs. The tray remains URL-driven and route-scoped.
- FR-5 — Search prints the active sort, a health legend, a description snippet per hit, and an honest note when no typed term is visible in the row; `MATCHES` stays conservative.
- FR-6 — CSS repaints nav links ink, eyebrows rust, cards paper, card text warm muted, and secondary buttons neutral paper/rust-outline.
- FR-7 — Measured success: live score >=7.3 with contrast 0 and overflow 0 on home/project/search/compare/lists at 1440/390. If honest changes cannot reach it, report the achieved score and the exact data gap rather than faking a number.
- FR-8 — A description exactly at the cut limit is visibly marked with `…`; evidence status must say `partial`, never `Stated on this page`, when per-claim evidence is incomplete.
- FR-9 — Compare diff cells carry a text marker as well as colour, project names link to their pages, and the flip callout must not reference an unestablished lead.
- FR-10 — Search evidence stays on one readable line by allowing at least 280px per result card; `MATCHES` remains conservative.

## Rejected alternatives

- Curating choose/avoid fields by hand in the DB — would be invented product data, not a derivation.
- Lowering the score threshold or reweighting dimensions — the weights were fixed before the first score.
- Copying the skeleton wholesale — its contrast, header, tray and copy defects were explicitly excluded.
