---
title: "2026-11-26 — Reforged UI port plan"
type: plan
status: planned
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
SEARCH = ROOT / "crates" / "web" / "assets" / "js" / "search.js"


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
# FAIL: ... 6 tests ... there are 6 failures (markers absent)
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

## Slice 4 — GREEN search recovery

In `crates/web/assets/js/search.js`:

1. Replace the empty-state body with recovery actions built by `el()` nodes:

```javascript
function emptyState(icon, title, desc) {
  return el('div', { class: 'empty-state' }, [
    el('div', { class: 'empty-state-icon' }, icon),
    el('p', { class: 'empty-state-title' }, title),
    el('p', { class: 'empty-state-description' }, desc),
    el('p', { class: 'empty-state-actions' }, [
      el('a', { href: '/search' }, 'Try fewer words'),
      el('a', { href: '/projects' }, 'Browse all projects'),
      el('a', { href: '/scout' }, 'Ask Scout')
    ])
  ]);
}
```

2. In `resultCard(p)`, compute query terms and append a match line:

```javascript
var terms = (new URLSearchParams(window.location.search).get('q') || '')
  .toLowerCase().split(/\s+/).filter(Boolean);
var hay = ((p.name || '') + ' ' + (p.description || '')).toLowerCase();
var matched = terms.filter(function (t) { return hay.indexOf(t) > -1; });
```

Add this element to the card's children after `badges`:

```javascript
matched.length ? el('p', { class: 'decision-match' }, 'MATCHES ' + matched.join(' · ')) : null
```

Verify:

```sh
cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port.TestSearchRecovery -v
# Ran 2 tests ... OK
```

## Slice 5 — verify wiring, not just source

Run the new guard and the three affected page-review guards (targeted only):

```sh
cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port \
  tests.unit.test_page_review_nav tests.unit.test_page_review_search \
  tests.unit.test_page_review_project_overview -v
# Ran 9 tests ... OK
```

Browser probe (uses the existing compiled binary with `CONCORD_ASSET_DIR` so no rebuild
is needed for asset-only changes): start the local server with
`CONCORD_ASSET_DIR=/home/alvaro/code/rust/concord/crates/web/assets`, then at 1440 and
390 check:

- project overview contains `[data-reforged="decision-brief"]`, 3 grid blocks, no
  `innerHTML` in served scripts;
- `/search?q=analytics` zero-result state contains the three recovery links;
- header overflow 0 at 390 and every nav link height >=44px;
- computed contrast of the new brief's text >=4.5:1.

No Rust binary rebuild is required because handlers and templates are untouched. A later
deploy builds the binary normally, which embeds the updated assets.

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
