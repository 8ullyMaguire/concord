"""Targeted guard for page-review row 17: board controls were under 44px.

Measured live at both widths: 50 cards in `inbox`, 0 in the other eight columns,
filter input 895x40 (1440) / 271x40 (390), move selects 254x23, 0 pager controls,
document overflow 0. Card labels were `Feature #1892` because board.js fetches
only the first 50 features; resolving id 1892 needs 8 feature pages (recorded
as a SUGGESTION, not landed here).
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
JS = ROOT / "crates" / "web" / "assets" / "js" / "board.js"


def board_source():
    return (ROOT / "crates" / "web" / "src" / "project.rs").read_text()


class TestBoardControls(unittest.TestCase):
    def test_filter_input_has_a_44px_target(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.board-controls input\[type=search\]\s*\{[^}]*min-height:\s*44px")

    def test_move_selects_have_a_44px_target(self):
        css = CSS.read_text()
        self.assertRegex(css, r'#kanban-board select\[id\^="mv-"\]\s*\{[^}]*min-height:\s*44px')

    def test_show_all_button_has_a_44px_target(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#board-show-all\s*\{[^}]*min-height:\s*44px")

    def test_board_hooks_remain(self):
        src = board_source()
        self.assertIn("kanban-board", src)
        js = JS.read_text()
        self.assertIn("board-filter", js)
        self.assertIn("titleOf", js)


if __name__ == "__main__":
    unittest.main()
