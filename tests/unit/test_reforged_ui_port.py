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


def search_source():
    text = TOP.read_text()
    start = text.index("pub async fn search")
    try:
        end = text.index("pub async fn ", start + len("pub async fn search"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestDecisionBrief(unittest.TestCase):
    def test_index_injects_a_bounded_decision_brief(self):
        src = INDEX.read_text()
        self.assertIn('data-reforged', src)
        self.assertIn('decision-brief', src)
        self.assertIn('What this page does not know', src)
        self.assertIn('Not stated', src)
        self.assertIn("endsWith('.')", src)
        self.assertNotIn('innerHTML', src)


class TestSearchRecovery(unittest.TestCase):
    def test_zero_result_state_has_recovery_actions(self):
        src = search_source()
        self.assertIn('empty-state-actions', src)
        self.assertIn('Try fewer words', src)
        self.assertIn('Browse all projects', src)
        self.assertIn('Ask Scout', src)

    def test_result_rows_explain_matches(self):
        src = search_source()
        self.assertIn('MATCHES', src)
        self.assertIn('query_terms', src)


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

    def test_mobile_nav_packs_from_the_first_link(self):
        css = CSS.read_text()
        block = css[css.index('@media (max-width: 700px)'):]
        self.assertIn('justify-content: flex-start', block)


if __name__ == '__main__':
    unittest.main()
