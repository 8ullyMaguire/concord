# docs/plans/2026-11-26-reforged-ui-port.md — plan card

Source: `docs/plans/2026-11-26-reforged-ui-port.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

spec: docs/specs/2026-11-26-reforged-ui-port-spec.md
- `docs/specs/2026-11-26-reforged-ui-port-spec.md`
- `docs/plans/2026-11-26-reforged-ui-port.md`
- `docs/plans/refactor-roadmap.md` — new dated section above `## Non-goals`, status
- `docs/plans/page-review-ledger.md` — post-review row R40, status `planned`.
test -f docs/specs/2026-11-26-reforged-ui-port-spec.md && \
test -f docs/plans/2026-11-26-reforged-ui-port.md && echo DOCS_OK
Create `tests/unit/test_reforged_ui_port.py` with one class per requirement. Exact content:
TOP = ROOT / "crates" / "web" / "src" / "top.rs"
Append to the end of `crates/web/assets/css/style.css`:
Append to `crates/web/assets/js/index.js`, inside a new IIFE before the final `})();` is
crates/web/src crates/web/assets/js` found only the two reads in `search.js`. The file was

## Copy-pasteable code / commands

cd /home/alvaro/code/rust/concord
test -f docs/specs/2026-11-26-reforged-ui-port-spec.md && \
test -f docs/plans/2026-11-26-reforged-ui-port.md && echo DOCS_OK
# DOCS_OK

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

cd /home/alvaro/code/rust/concord
python3 -m unittest tests.unit.test_reforged_ui_port -v
# Ran 5 tests ... FAILED (failures=5)

## Verification command and expected output

Verify:
test -f docs/specs/2026-11-26-reforged-ui-port-spec.md && \
test -f docs/plans/2026-11-26-reforged-ui-port.md && echo DOCS_OK
## Slice 1 — RED test file
RED command and expected output before implementation:
Verify:
    if (!header || !detail || !/^\/projects\/[^/]+\/?$/.test(window.location.pathname)) return;
Verify:
# Ran 1 test ... OK
dead code, so putting recovery links there would have produced a green source test and an
Verify:
## Slice 5 — verify wiring, not just source
test plus `cargo check`. At 1440 and 390 this verified:
- Fill ledger row R40 with the exact test line and the browser measurements.
- All 6 new tests pass after being RED.

## RED/GREEN evidence

## Slice 1 — RED test file
RED command and expected output before implementation:
# Ran 5 tests ... FAILED (failures=5)
## Slice 2 — GREEN CSS tokens
## Slice 3 — GREEN decision brief
## Slice 4 — GREEN search recovery (server-rendered)
dead code, so putting recovery links there would have produced a green source test and an
After GREEN:
- All 6 new tests pass after being RED.
- The 3 affected page-review guards remain green.
