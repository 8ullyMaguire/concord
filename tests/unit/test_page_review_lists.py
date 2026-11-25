"""Targeted guard for page-review row 15: /lists is a real page but a thin one.

Measured live at both widths: title `🐴 Lists — Concord` (18 chars), h1 `Lists`,
main innerText 109 chars, CTA `Browse projects` 141x40px with secondary styling,
overflow 0. The 2026-11-20 raw-JSON 404 is fixed. The candidate adds the shared
page-head and a 44px tap target for the only action.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "top.rs"
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"


def lists_source():
    text = RS.read_text()
    start = text.index("pub async fn lists(headers")
    try:
        end = text.index("pub async fn ", start + len("pub async fn lists(headers"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestListsLanding(unittest.TestCase):
    def test_page_head_is_present(self):
        src = lists_source()
        self.assertIn('"page-eyebrow"', src)
        self.assertIn('"h1"', src)

    def test_action_is_unchanged(self):
        src = lists_source()
        self.assertIn('"Browse projects"', src)
        self.assertIn('"/projects"', src)

    def test_action_has_a_44px_target(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.page-head \.btn\s*\{[^}]*min-height:\s*44px")

    def test_no_raw_json_fallback(self):
        self.assertNotIn("not_found", lists_source())


if __name__ == "__main__":
    unittest.main()
