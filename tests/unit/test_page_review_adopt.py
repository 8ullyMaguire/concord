"""Targeted guard for page-review row 13: /adopt's empty-state contradiction.

Measured live at both widths: h1 `Adopt an abandoned project`, 0 list items and
main text ending "Nothing is dormant right now. 23 of 75 projects have a measured
commit history, and the longest measured silence is 85.5 days." — 85.5 is below
the 90-day rule stated in the intro, so the state is correct but the sentence
reads as a contradiction.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "lib.rs"


def adopt_source():
    text = RS.read_text()
    start = text.index("async fn adopt(State(db)")
    try:
        end = text.index("async fn ", start + len("async fn adopt("))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestAdoptEmptyState(unittest.TestCase):
    def test_empty_state_names_the_threshold(self):
        src = adopt_source()
        self.assertNotIn("Nothing is dormant right now.", src)
        self.assertIn("90-day", src)

    def test_heading_and_list_path_remain(self):
        src = adopt_source()
        self.assertIn('"h1"', src)
        self.assertIn('"adoption-list"', src)

    def test_numbers_still_come_from_the_query(self):
        src = adopt_source()
        self.assertIn("pool.measured", src)
        self.assertIn("pool.total", src)
        self.assertIn("pool.longest_silence", src)


if __name__ == "__main__":
    unittest.main()
