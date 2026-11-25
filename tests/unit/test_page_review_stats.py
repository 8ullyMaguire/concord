"""Targeted guard for page-review row 11: /stats has no orientation copy.

Measured live at both widths: no eyebrow or lede, h1 `Statistics` followed
immediately by a 1216-char census table; 11 tables rendered, 0 snake_case
labels (the 2026-11-20 findings are fixed), document overflow 0. The first
table sits inside `.table-scroll` with overflow-x:auto and 376px content in a
300px viewport at 390px, so a scroll hint, not a width patch, is the fix.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "top.rs"


def stats_source():
    text = RS.read_text()
    start = text.index("pub async fn stats")
    try:
        end = text.index("pub async fn ", start + len("pub async fn stats"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestStatsOrientation(unittest.TestCase):
    def test_page_has_an_eyebrow(self):
        self.assertIn('"page-eyebrow"', stats_source())

    def test_lede_explains_the_provenance_split(self):
        src = stats_source()
        self.assertIn("One census of the projects you may see", src)
        self.assertIn("provenance split", src)

    def test_lede_states_the_scroll_affordance(self):
        self.assertIn("scroll sideways", stats_source())

    def test_live_sections_are_still_mounted(self):
        src = stats_source()
        for sid in ("stats-summary", "stats-latency", "stats-responsiveness", "stats-rising"):
            self.assertIn(sid, src)


if __name__ == "__main__":
    unittest.main()
