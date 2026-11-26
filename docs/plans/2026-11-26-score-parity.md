# Plan: 2026-11-26 — score parity for the shipped Concord UI

Date: 2026-11-26
Branch: `page-review`
Spec: `docs/specs/2026-11-26-score-parity-spec.md`

## Step 1 — finish the visual migration (CSS only)

**Status: shipped f062d65; ledger R51.**

Append a `/* Score parity visual cleanup */` block at the end of `crates/web/assets/css/style.css`:

```css
.site-nav a { color: var(--rf-ink); }
.site-nav a:hover { background: var(--rf-paper); color: var(--rf-accent); }
.site-nav a.active { color: var(--rf-accent); border-bottom-color: var(--rf-accent); }
.page-eyebrow { color: var(--rf-accent); }
.card { background: var(--rf-paper); border-color: var(--rf-rule); color: var(--rf-ink); }
.card-text { color: var(--rf-muted); }
.btn-secondary, .cookie-notice .btn-secondary {
  background: var(--rf-paper); border-color: var(--rf-rule); color: var(--rf-ink);
}
.badge { background: var(--rf-paper); color: var(--rf-ink); border-color: var(--rf-rule); }
.health-pill { background: var(--rf-paper); color: var(--rf-accent); }
.health-unmeasured { color: var(--rf-muted); }
```

Add source guards in `tests/unit/test_reforged_ui_port.py::TestScoreParityVisual` for the block and for the absence of a bare `background: #fff` in that block.

Verify:

```sh
cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityVisual -v
# Ran N tests ... OK
```

Then inject the block on the live home page at 1440/390 and re-read with `probe-compare.js`: contrast 0, overflow 0, nav link colour `rgb(23, 21, 15)`, card background `rgb(247, 244, 236)`.

## Step 2 — humanize enums, mark truncation, derive choose/avoid

**Status: shipped 4368f12; ledger R52.**

In `crates/web/src/lib.rs`:

```rust
fn humanize_enum(value: &str) -> String;          // "complaint_first" -> "complaint first"
fn marked_excerpt(value: &str, limit: usize) -> String; // adds … when cut
fn brief_choose_if(description: &str, stage: &str, because: &str) -> String;
fn brief_avoid_if(stage: &str, because: &str, health: Option<f64>) -> String;
```

Rules:

- `brief_choose_if`: use the description's "for …" clause if present. Otherwise, when `stage_because` says commits but no release, render "From the stated stage: you accept an early project with commits but no shipped release." Never say the maintainers chose it.
- `brief_avoid_if`: when `stage == "dormant"`, quote `stage_because`. When `health` is none and no stage reason exists, render "You need a measured maintenance signal; this page has none." Otherwise `Not stated`.
- `marked_excerpt` is used for the project subtitle, never for stored data.

In `crates/web/src/top.rs` and `crates/web/src/compare.rs`, use `humanize_enum` for governance, visibility, intake and stage values.

Verify:

```sh
python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityCopy -v
cargo check -p concord-web
```

Inject the candidate brief at 1440/390: 5 blocks, choose/avoid no longer empty for a sprout project with a stated reason, no invented pricing/alternatives, contrast 0, overflow 0.

## Step 3 — align compare as a table with an add affordance

**Status: shipped 1c466fe; ledger R53.**

In `crates/web/src/compare.rs`:

- load `concord_db::projects::list_projects(&pool)` for a server-rendered `<datalist id="compare-slugs">`;
- connect the input with `list="compare-slugs"`;
- replace `.compare-grid` cards with `<table class="compare-table">`: first column is the field label, one column per selected project;
- add `class="compare-diff"` to a cell when the field's values differ across selected projects;
- keep the constraint callout and flip condition.

CSS scoped to `.compare-page .compare-table`: borders `var(--rf-rule)`, sticky-ish header row not required, `td` wrap, `.compare-diff { border-left: 3px solid var(--rf-accent); }`.

Verify:

```sh
python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityCompare -v
cargo check -p concord-web
```

Inject at `/compare?projects=lorebook,commons`: 7 field rows, 2 project columns, at least 1 diff-marked row, datalist present, contrast 0, overflow 0.

## Step 4 — explain search results

**Status: shipped a6c70ab; ledger R54.**

In `crates/web/src/top.rs::search`:

- print `Sorted by {result.sort}; this is the server's order, not a popularity ranking.`;
- print `Health is a 0–1 score; unmeasured means no score was recorded.`;
- render a `description` excerpt per hit with `marked_excerpt`;
- when no typed term is visible in name/description, print `No typed term is visible in this row; it may have matched a tag or language.`;
- keep `MATCHES` limited to visible terms and `EVIDENCE` limited to row fields.

Verify:

```sh
python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParitySearch -v
cargo check -p concord-web
```

Inject at `/search?q=governance`: ranks 1–7, 7 snippets, sort line, health legend, no unsupported match claims, contrast 0, overflow 0.

## Step 6 — close the re-score defects (refinement)

**Status: shipped accd503 (R55) and refined again 982689c (R56).**

After the first parity deploy (`439b5ee`), live scored below the skeleton because:
the project description at exactly 240 chars lost its `…`; Basis said `Evidence: Stated on this page` while per-claim evidence was partial; compare used colour-only diff marks, an unanchored `lead` in the flip copy, and unlinked project names; search evidence wrapped mid-word in narrow cards.

Add `TestScoreParityRefinement` guards, then patch:

```rust
// lib.rs
if chars.len() >= limit { /* add … */ }
"Evidence: partial — see per-claim evidence"

// compare.rs
body.open("a", &[("href", &format!("/projects/{}", project.slug))]) // column header
body.text(" differs"); // text marker beside the coloured cell
"Flip this decision if your use case depends on a stated licence, a measured health gap or a newcomer response; this table shows the differences, not which one wins."
```

CSS: `.project-list[data-grid="browse"] { grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); }`

Verify: `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityRefinement -v && cargo check -p concord-web`.

## Step 5 — deploy and re-score only after the local gates pass

**Status: deployed `825223f`; final score 6.9/10 against skeleton 7.3/10. Parity not reached; see R58 for the exact data/IA blockers.**

Run the light gates once:

```sh
python3 scripts/check_spec_drift.py && python3 scripts/check_e2e_sync.py
```

Then deploy once (user's "continue until score parity" authorizes this final verification):

```sh
ssh thinkcentre 'cd /personal/documents/code/rust/concord && make deploy'
```

Verify the live version, canary the probe, sweep home/project/search/compare/lists at 1440/390, apply the fixed weights, and record the score in `comparison-report-final.md`, the roadmap, ledger and HANDOFF.

Success criterion: live score >= 7.3. If honest changes do not reach it, write the achieved score and name the exact field or IA gap; do not fabricate data to close the gap.

## Rejected alternatives

- Reweighting the score.
- Seeding curated choose/avoid fields.
- A React rewrite.
- A global compare tray or client-only compare state.
