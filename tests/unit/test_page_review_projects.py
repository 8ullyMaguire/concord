"""Targeted guard for page-review row 8: the catalogue gave no count/order cue.

Measured live at both widths: 75 `li` cards, 0 pager controls, and a lede that
said only "75 projects in the catalogue" while `list_projects` orders by id.
The candidate states that all are shown and in the order they were added.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "lib.rs"


def index_source():
    text = RS.read_text()
    start = text.index("async fn project_index")
    try:
        end = text.index("async fn ", start + len("async fn project_index"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestProjectIndexCountCue(unittest.TestCase):
    def test_lede_states_all_are_shown(self):
        self.assertIn("all shown", index_source())

    def test_lede_states_the_real_order(self):
        self.assertIn("order they were added", index_source())

    def test_card_markup_is_untouched(self):
        src = index_source()
        self.assertIn('"project-card-desc"', src)
        self.assertIn('"project-card-badges"', src)


if __name__ == "__main__":
    unittest.main()
