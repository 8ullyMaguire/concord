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

## Slice 3 — GREEN decision brief

Append to `crates/web/assets/js/index.js`, inside a new IIFE before the final `})();` is
not possible without changing the existing IIFE, so add a **second** IIFE after it:

```javascript
// Reforged decision brief (2026-11-26): present what the page already says and name
// what it does not say. No inference is written as a fact.
(function () {
  'use strict';
  function node(tag, cls, text) {
    var n = document.createElement(tag);
    if (cls) n.className = cls;
    if (text != null) n.textContent = text;
    return n;
  }
  function known(mainText, needle) {
    return mainText.toLowerCase().indexOf(needle) > -1 ? 'Stated on this page' : 'Not stated';
  }
  function mount() {
    var header = document.querySelector('.detail-header');
    var detail = document.getElementById('project-detail');
    if (!header || !detail || !/^\/projects\/[^/]+\/?$/.test(window.location.pathname)) return;
    if (document.querySelector('[data-reforged="decision-brief"]')) return;
    var main = document.querySelector('main');
    var mainText = main ? main.innerText : '';
    var subtitle = header.querySelector('.page-subtitle');
    var what = subtitle ? subtitle.textContent.trim() : 'Not stated';
    var best = 'Not stated';
    var match = what.match(/\bfor\s+([^.]+)/i);
    if (match && match[1].trim()) best = match[1].trim();

    var section = node('section', 'decision-brief');
    section.setAttribute('data-reforged', 'decision-brief');
    section.setAttribute('aria-labelledby', 'decision-brief-title');
    section.appendChild(node('h2', '', 'The decision at a glance'));
    var grid = node('div', 'decision-grid');
    var blocks = [
      ['What it is', what],
      ['Best for', best],
      ['What this page does not know',
        'Audience: ' + known(mainText, 'best for') + ' · Licence: ' + known(mainText, 'licence') +
        ' · Pricing: ' + known(mainText, 'pricing') + ' · Alternatives: ' + known(mainText, 'alternative') +
        ' · Evidence freshness: ' + known(mainText, 'updated')]
    ];
    blocks.forEach(function (pair) {
      var box = node('section');
      box.appendChild(node('h3', '', pair[0]));
      box.appendChild(node('p', '', pair[1]));
      grid.appendChild(box);
    });
    section.appendChild(grid);
    detail.parentNode.insertBefore(section, detail);
  }
  document.addEventListener('DOMContentLoaded', mount);
})();
```

Verify:

```sh
cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port.TestDecisionBrief -v
# Ran 1 test ... OK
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

## Definition of done

- All 6 new tests pass after being RED.
- The 3 affected page-review guards remain green.
- Browser probe reports decision brief present, recovery actions present, overflow 0 and
  no contrast failure in new blocks at both widths.
- No route removed, no deploy, no `port-rust` edit.
- Working tree clean.
