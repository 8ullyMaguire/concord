"""Targeted guard for page-review row 28: the list detail rendered every entry twice.

Measured live at 390px: server `main.container > ul.entries` 463 rows / 25,491px
tall at y=896, then #list-root 9,301px at y=26,403; doc 36,350px. Both copies
were visible. list.js already paginates (25) and dedupes its own view; the flat
server copy was left behind. Remove it only after the JS view renders, keeping
the server list for readers without JavaScript.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
JS = ROOT / "crates" / "web" / "assets" / "js" / "list.js"
RS = ROOT / "crates" / "web" / "src" / "detail.rs"


class TestListDetailDuplicate(unittest.TestCase):
    def test_js_removes_the_static_entries_after_render(self):
        js = JS.read_text()
        self.assertIn("staticEntries.remove()", js)
        render = js.index("function renderView()")
        removal = js.index("staticEntries.remove()")
        self.assertGreater(removal, render)

    def test_server_fallback_is_still_emitted(self):
        rs = RS.read_text()
        start = rs.index("pub async fn list(")
        end = rs.index("/// `/projects/{slug}/milestones/{id}`", start)
        src = rs[start:end]
        self.assertIn('("class", "entries")', src)
        self.assertIn('"list-root"', src)

    def test_js_pagination_and_dedupe_remain(self):
        js = JS.read_text()
        self.assertIn("PAGE_SIZE = 25", js)
        self.assertIn("function dedupe(", js)


if __name__ == "__main__":
    unittest.main()
