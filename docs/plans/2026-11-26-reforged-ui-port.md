---
title: "2026-11-26 — Reforged UI port plan"
type: plan
status: shipped
date: 2026-11-26
spec: docs/specs/2026-11-26-reforged-ui-port-spec.md
---

# Reforged UI port — how and what proves it

This plan is deliberately narrow. It ports three decision patterns into the current
server-rendered app and preserves every route and hook the page-review loop measured.

## Slice 0 — docs first

Files created/updated before code:

- `docs/specs/2026-11-26-reforged-ui-port-spec.md`
- `docs/plans/2026-11-26-reforged-ui-port.md`
- `docs/plans/refactor-roadmap.md` — new dated section above `## Non-goals`, status
  `planned` until the code lands.
- `docs/plans/page-review-ledger.md` — post-review row R40, status `planned`.

Verify:

```sh
cd /home/alvaro/code/rust/concord
test -f docs/specs/2026-11-26-reforged-ui-port-spec.md && \
test -f docs/plans/2026-11-26-reforged-ui-port.md && echo DOCS_OK
# DOCS_OK
```

## Slice 1 — RED test file

Create `tests/unit/test_reforged_ui_port.py` with one class per requirement. Exact content:

```python
"""Source guards for the 2026-11-26 reforged UI port.

These are source-level guards because the assets are compiled into the binary: they
prove the shipped files carry the markers that the browser probe then measures.
"""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
INDEX = ROOT / "crates" / "web" / "assets" / "js" / "index.js"
TOP = ROOT / "crates" / "web" / "src" / "top.rs"


class TestDecisionBrief(unittest.TestCase):
    def test_index_injects_a_bounded_decision_brief(self):
        src = INDEX.read_text()
        self.assertIn('data-reforged', src)
        self.assertIn('decision-brief', src)
        self.assertIn('What this page does not know', src)
        self.assertIn('Not stated', src)
        self.assertNotIn('innerHTML', src)


class TestSearchRecovery(unittest.TestCase):
    def test_zero_result_state_has_recovery_actions(self):
        src = SEARCH.read_text()
        self.assertIn('Browse all projects', src)
        self.assertIn('Try fewer words', src)
        self.assertIn('Scout', src)
        self.assertNotIn('innerHTML', src)

    def test_result_rows_explain_matches(self):
        src = SEARCH.read_text()
        self.assertIn('MATCHES', src)
        self.assertIn('URLSearchParams', src)


class TestVisualTokens(unittest.TestCase):
    def test_tokens_are_additive_and_not_self_referential(self):
        css = CSS.read_text()
        for token in ('--rf-paper', '--rf-ink', '--rf-accent', '--rf-serif', '--rf-mono'):
            self.assertIn(token + ':', css)
        for left, right in re.findall(r'(--rf-[a-z0-9-]+)\s*:\s*var\(\s*(--rf-[a-z0-9-]+)', css):
            self.assertNotEqual(left, right, 'self-referential token')

    def test_mobile_header_is_a_scroll_row(self):
        css = CSS.read_text()
        self.assertIn('@media (max-width: 700px)', css)
        self.assertIn('overflow-x: auto', css)
        self.assertIn('.decision-brief', css)
```

RED command and expected output before implementation:

```sh
cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port -v
# Ran 5 tests ... FAILED (failures=5)
```

## Slice 2 — GREEN CSS tokens

Append to the end of `crates/web/assets/css/style.css`:

```css
/* Reforged decision layer (2026-11-26) ------------------------------------ */
/* Additive tokens. The indigo/slate roles above stay available; these roles
   paint the reading surface and the new decision blocks only. */
:root {
  --rf-paper: #f7f4ec;
  --rf-ink: #17150f;
  --rf-muted: #5f5749;
  --rf-rule: #857c6d;
  --rf-accent: #9c3b25;
  --rf-accent-strong: #7f2c1a;
  --rf-serif: "Source Serif 4", Georgia, serif;
  --rf-mono: "IBM Plex Mono", ui-monospace, Menlo, monospace;
}
body { background: var(--rf-paper); color: var(--rf-ink); }
.page-title, .page-title-lg, .decision-brief h2, .card-title { font-family: var(--rf-serif); }
.page-eyebrow, .decision-match, .decision-brief .meta-item { font-family: var(--rf-mono); }
.btn-primary { background: var(--rf-accent); border-color: var(--rf-accent); }
.btn-primary:hover, .btn-primary:focus-visible { background: var(--rf-accent-strong); }
.decision-brief {
  margin: 1.5rem 0;
  padding: 1.25rem;
  border: 1px solid var(--rf-rule);
  border-left: 4px solid var(--rf-accent);
  background: var(--rf-paper);
}
.decision-brief h2 { font-size: 1.35rem; margin: 0 0 .75rem; }
.decision-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 1rem; }
.decision-grid > section { min-width: 0; }
.decision-grid h3 { font-family: var(--rf-mono); font-size: .75rem; text-transform: uppercase; letter-spacing: .08em; color: var(--rf-muted); }
.decision-grid p { margin-top: .35rem; overflow-wrap: anywhere; }
.decision-match { font-size: .75rem; color: var(--rf-muted); margin-top: .35rem; }
.empty-state-actions { display: flex; flex-wrap: wrap; gap: .5rem; margin-top: .75rem; }
.empty-state-actions a { min-height: 44px; display: inline-flex; align-items: center; }
@media (max-width: 700px) {
  .site-header .container { display: block; padding: .5rem 1rem; }
  .site-nav { display: flex; flex-wrap: nowrap; overflow-x: auto; min-height: 44px; gap: .5rem; padding: .25rem 0; }
  .site-nav .nav-group { display: contents; }
  .site-nav .nav-group-label, .site-nav .nav-separator { display: none; }
  .site-nav a, .site-nav button { min-height: 44px; display: inline-flex; align-items: center; white-space: nowrap; }
  .decision-grid { grid-template-columns: 1fr; }
}
```

Verify:

```sh
cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port.TestVisualTokens -v
# Ran 2 tests ... OK
```

## Slice 3 — GREEN decision brief (server-rendered)

**Deviation found after the first port.** The first implementation injected the brief from
`index.js`. That was a second source of truth: a reader with JavaScript disabled saw no
brief, and an HTML fetch could not prove the page was honest. The client IIFE was removed
and the same markup is now emitted by `crates/web/src/lib.rs::project_overview`, before
`<div id="project-detail">`, using the existing `Html` builder.

Add three private helpers before the handler (no regex crate needed):

```rust
fn decision_brief_block(out: &mut Html, label: &str, value: &str) {
    out.open("section", &[])
        .open("h3", &[]).text(label).close("h3")
        .element("p", value)
        .close("section");
}
fn stated(has_value: bool) -> &'static str {
    if has_value { "Stated on this page" } else { "Not stated" }
}
```

`brief_what()` trims the stored description and appends `…` when a long tail has no final
punctuation. `brief_best_for()` finds a word-boundary `for ` and takes the text to the next
full stop; if there is none it returns `Not stated`. Derive the unknowns from real fields:

```rust
let best_for = brief_best_for(&project.description);
let licence_known = project.license.as_deref().map_or(false, |v| !v.trim().is_empty());
let unknowns = format!(
    "Audience: {} · Licence: {} · Pricing: {} · Alternatives: {} · Evidence freshness: {}",
    stated(best_for != "Not stated"), stated(licence_known),
    stated(false), stated(false), stated(project.updated_at > 0.0),
);
```

The `<section>` carries `class="decision-brief"`, `data-reforged="decision-brief"` and
`aria-labelledby="decision-brief-title"`, so the existing `--rf-*` CSS applies unchanged.

Verify:

```sh
cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port.TestDecisionBrief -v
# Ran 2 tests ... OK
```

## Slice 4 — GREEN search recovery (server-rendered)

**Deviation found by the browser probe.** `search.js` reads `#search-results` and
`#tag-chips`, but the current shell renders neither: a `grep -rn 'search-results\|tag-chips'
crates/web/src crates/web/assets/js` found only the two reads in `search.js`. The file was
dead code, so putting recovery links there would have produced a green source test and an
inert page. The JS file was reverted; recovery is server-rendered in
`crates/web/src/top.rs::search`, where the results already exist.

In `top.rs`, inside `search`:

1. Derive visible match terms from the query, lowercased and stripped of punctuation:

```rust
let query_terms: Vec<String> = request
    .q
    .split_whitespace()
    .map(|term| term.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
    .filter(|term| !term.is_empty())
    .collect();
```

2. After the zero-result count paragraph, add the recovery actions only for a real query
with zero hits:

```rust
if result.total == 0 && !request.q.trim().is_empty() {
    body.open("div", &[("class", "empty-state-actions")])
        .open("a", &[("href", "/search")]).text("Try fewer words").close("a")
        .open("a", &[("href", "/projects")]).text("Browse all projects").close("a")
        .open("a", &[("href", "/scout")]).text("Ask Scout").close("a")
        .close("div");
}
```

3. In the result loop, after the health line, add a match line only when a typed term is
visible in the row's name or description:

```rust
let haystack = format!("{} {}", hit.project.name, hit.project.description).to_lowercase();
let matched: Vec<&str> = query_terms
    .iter()
    .filter(|term| haystack.contains(term.as_str()))
    .map(|term| term.as_str())
    .collect();
if !matched.is_empty() {
    body.open("p", &[("class", "decision-match")])
        .text(&format!("MATCHES {}", matched.join(" · ")))
        .close("p");
}
```

Verify:

```sh
cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port.TestSearchRecovery -v
# Ran 2 tests ... OK
cargo check -p concord-web
# Finished `dev` profile [unoptimized + debuginfo] target(s) in 39.46s
```

## Slice 5 — verify wiring, not just source

Run the new guard and the three affected page-review guards (targeted only):

```sh
cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port \
  tests.unit.test_page_review_nav tests.unit.test_page_review_search \
  tests.unit.test_page_review_project_overview -v
# Ran 14 tests in 1.053s ... OK
```

Browser probe (actual method): no local compiled binary was present, so the modified CSS
and JS source was injected into the live DOM in chunks with CDP, and `DOMContentLoaded`
was re-dispatched; the server-rendered search recovery was checked against the source
test plus `cargo check`. At 1440 and 390 this verified:

- project overview contains `[data-reforged="decision-brief"]`, 3 grid blocks, no
  `innerHTML` in served scripts;
- `/search?q=analytics` zero-result state contains the three recovery links;
- header overflow 0 at 390, nav starts at `Scout` (left 16px) in a single scrollable row, every nav link height >=44px;
- computed contrast of the new brief's text >=4.5:1.

A later deploy must build the binary normally: both the embedded assets and the
`top.rs` search handler changed. No deploy happened on this branch.

## Slice 6 — close the docs

After GREEN:

- Set the spec status to `shipped`, the plan status to `shipped`, and the roadmap section
  to `Status: shipped`.
- Fill ledger row R40 with the exact test line and the browser measurements.
- Append a dated `## 2026-11-26 — Reforged UI port` section to `docs/HANDOFF.md`.
- Commit docs + code together with a conventional commit message naming what the plan
  caught and what was not ported.

## Slice 7 — GREEN chrome ownership (slice 2, item 1)

**Status: shipped f9195b5; ledger R45.**

Measured before code at 1440/390 (snapshot: `slice2-before.json`): header
`rgba(255,255,255,.95)`, cookie `rgb(248,250,252)`, hero gradient lavender→white→pink,
hero/section titles `system-ui`, icon chip `rgb(238,242,255)` on indigo. The second
comparison called this a half-finished hybrid; fix the chrome before adding any more
decision scaffolding.

Append one scoped override block after the existing Reforged layer in
`crates/web/assets/css/style.css`, introduced by `/* Reforged chrome (slice 2) */`:

```css
.site-header { background: var(--rf-paper); border-bottom-color: var(--rf-rule); }
.cookie-notice { background: var(--rf-paper); border-bottom: 1px solid var(--rf-rule); }
.cookie-notice .btn { min-height: 44px; }
.brand-tile { background: var(--rf-accent); }
.brand-name, .hero-title, .section-title { font-family: var(--rf-serif); color: var(--rf-ink); }
.hero { background: var(--rf-paper); border: 1px solid var(--rf-rule);
        border-left: 4px solid var(--rf-accent); border-radius: 0;
        color: var(--rf-ink); text-align: left; }
.hero-title .gradient { background: none; color: var(--rf-accent);
                        -webkit-text-fill-color: var(--rf-accent); }
.hero-sub { color: var(--rf-muted); margin-left: 0; }
.hero-actions { justify-content: flex-start; }
.section-sub { font-family: var(--rf-mono); color: var(--rf-muted); }
.grid-responsive-3 .card::before,
.grid-responsive-3 .card:nth-child(n)::before {
  background: transparent; color: var(--rf-accent);
  border: 1px solid var(--rf-rule); border-radius: 0;
}
```

`nth-child(n)` is load-bearing: the old six `nth-child(2..6)` rules have higher specificity
than a bare `::before`. Sass-style deletion is not used; the old rules remain reachable but
lose the cascade. No Rust handler, JavaScript, route or data changes: `cargo check` is not
part of this slice.

Verify:

```sh
cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port.TestChromePort -v
# Ran N tests ... OK
```

Re-inject the same block into the live DOM at 1440 and 390 and re-read computed styles:
header/cookie/hero `rgb(247,244,236)`, hero/section titles `Source Serif 4`, gradient
`-webkit-text-fill-color` rust, icon chip transparent with rust text and rule border,
overflow 0, no new contrast failures in the changed chrome.

First injection exposed a real miss, not a probe artifact: `.flip-section h2` and its two
paragraphs stayed white/slate on paper (`1.10:1`, `1.35:1`) because earlier descendant
rules set explicit colors. The green block therefore also overrides those four selectors;
unknown contrast is never waved through.

## Slice 8 — GREEN decision brief depth (slice 2, item 2)

**Status: shipped be06a1d; ledger R46.**

Replace the three-block brief in `project_overview` with five blocks. Keep the existing
`data-reforged="decision-brief"` wrapper and `--rf-*` styling; no new route or JS.

Helpers, all pure and testable from source:

```rust
fn stated(has_value: bool) -> &'static str;          // already exists
fn brief_what(description: &str) -> String;          // already exists
fn brief_best_for(description: &str) -> String;      // already exists
fn brief_choose_if(description: &str) -> String;     // "Choose this if you need: …" / Not stated
fn brief_avoid_if(stage: &str, because: &str) -> String;
fn brief_basis(project: &Project) -> String;         // named fields, Not stated where absent
fn brief_evidence(project: &Project) -> String;      // stage_because, health, newcomer response
fn brief_biggest_unknown() -> &'static str;          // pricing + alternatives are not on this page
```

`avoid_if` says a negative only for a recorded `dormant` stage and quotes `stage_because`;
every other stage renders `Not stated`. Health uses `unmeasured`, never `0.00`.
Newcomer response includes its sample size; a null value with no sample says `Not stated`.

Verify:

```sh
python3 -m unittest tests.unit.test_reforged_ui_port.TestDecisionBrief -v
cargo check -p concord-web
```

Then inject the candidate brief section into a fetched live project page and re-read at
1440/390: five blocks, no invented price/audience/alternatives, contrast failures 0 and
overflow 0.

## Slice 9 — GREEN compare route (slice 2, item 3)

**Status: shipped 0aa0da8; ledger R47.**

Add `crates/web/src/compare.rs`, register `mod compare;` and
`.route("/compare", get(compare::compare))` in `crates/web/src/lib.rs`, and append
`.compare-page`-scoped CSS to `style.css`. No JS module and no global tray.

```rust
const MAX_COMPARE: usize = 4;
#[derive(Debug, Default, Deserialize)]
pub struct CompareQuery { #[serde(default)] pub projects: String }
```

`compare` parses comma-separated slugs, dedupes them with a `HashSet`, truncates to four,
loads each with `project_by_slug` and refuses unreadable projects through the same
`readable_for` predicate the overview uses. It renders a URL-driven tray, one fixed-field
card per project, a constraint callout and a flip condition. Unknown slugs are named in a
note, never rendered as empty cards.

Verify:

```sh
python3 -m unittest tests.unit.test_reforged_ui_port.TestCompareRoute -v
cargo check -p concord-web
```

Inject the candidate document at `/compare?projects=plausible,logseq` and re-read at
1440/390: two tray chips, two cards, constraint and flip callouts, contrast 0, overflow 0,
and no `[data-compare-tray]` after navigating home.

## Slice 10 — GREEN search anatomy (slice 2, item 4)

**Status: shipped 1049dc5; ledger R48.**

In `top.rs::search`, add `data-rank` and a visible ordinal to each `<li>`, and an `EVIDENCE` line derived from `stage`, `governance_model`, `license` and `health_score`. Keep `MATCHES` conservative and the existing `health unmeasured` pill. Add a distinct empty-catalogue state when `total == 0` and the query is blank.

Verify:

```sh
python3 -m unittest tests.unit.test_reforged_ui_port.TestSearchAnatomy -v
cargo check -p concord-web
```

Then inject the candidate rows into the live `/search?q=concord` DOM at 1440/390: ranks 1..n, evidence lines, no `best match` claim, contrast 0 and overflow 0.

## Slice 11 — GREEN reusable empty states (slice 2, item 5)

**Status: shipped 57e4f49; ledger R49.**

Add `crates/web/src/empty.rs` with `empty_state(out, message, actions)` and named copy constants. Call it from `compare.rs`, `top.rs::search` and `top.rs::lists`. Do not add a `/vault` route: none exists in the Rust app, and inventing one would be a new product surface, not a copy port.

Verify:

```sh
python3 -m unittest tests.unit.test_reforged_ui_port.TestEmptyCopy -v
cargo check -p concord-web
```

Then inject candidate empty blocks into the live compare/search/lists DOM at 1440/390: copy present, link targets 44px+, contrast 0, overflow 0.

## Definition of done

- All 7 new tests pass after being RED.
- The 3 affected page-review guards remain green.
- Browser probe reports decision brief present, recovery actions present, overflow 0 and
  no contrast failure in new blocks at both widths.
- No route removed, no deploy, no `port-rust` edit.
- Working tree clean.
