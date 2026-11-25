"""Targeted guard for page-review row 27: the project lists index had no h1 and 25px card links.

Measured live: 2 cards, 2 h3 titles, 0 h1; card title links 25px tall at
1440 and 390 (one wraps to 48px at 390); grid two columns at 1440, one at 390;
0 overflow. Fix adds a server-rendered h1 outside #lists-root and a scoped
44px target on the card title links. JS, data and card layout unchanged.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "detail.rs"
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
JS = ROOT / "crates" / "web" / "assets" / "js" / "lists.js"


def lists_source():
    text = RS.read_text()
    start = text.index("pub async fn lists(")
    return text[start:text.index("/// `/projects/{slug}/lists/{id}`", start)]


class TestListsPage(unittest.TestCase):
    def test_page_has_a_server_rendered_h1(self):
        src = lists_source()
        title = src.index('<h1 class="page-title">Lists</h1>')
        mount = src.index('"lists-root"')
        self.assertLess(title, mount)

    def test_card_links_have_44px_targets(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.list-cards \.card h3 a\s*\{[^}]*min-height:\s*44px")

    def test_mount_and_script_remain(self):
        src = lists_source()
        self.assertIn('"lists-root"', src)
        self.assertIn("lists.js", src)
        js = JS.read_text()
        self.assertIn("instance-wide", js)


if __name__ == "__main__":
    unittest.main()
