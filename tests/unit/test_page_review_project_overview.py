"""Targeted guard for page-review row 16: /projects/concord's h1 carried tags.

Measured live at both widths: h1 innerText was `concord\\nconcord\\nsprout` —
the project name, a slug badge duplicating it, and a stage badge. The candidate
keeps the badges but moves them into a `.detail-meta` row after the h1.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "lib.rs"
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"


def overview_source():
    text = RS.read_text()
    start = text.index("async fn project_overview(")
    try:
        end = text.index("async fn ", start + len("async fn project_overview("))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestProjectOverviewHeading(unittest.TestCase):
    def test_h1_closes_before_the_badges(self):
        src = overview_source()
        name = src.index('.text(&project.name).close("h1")')
        stage = src.index("stage_badge(&mut header", name)
        self.assertLess(name, stage, "badges must sit outside the h1")

    def test_badges_are_in_a_meta_row(self):
        src = overview_source()
        self.assertIn('"detail-meta"', src)
        self.assertIn('stage_badge(&mut header', src)
        self.assertIn('ai_badge(&mut header', src)

    def test_meta_row_has_layout(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.detail-header \.detail-meta\s*\{[^}]*display:\s*flex")

    def test_actions_and_header_remain(self):
        src = overview_source()
        for frag in ("detail-header", "detail-actions", "project-join", "Open board", "All projects"):
            self.assertIn(frag, src)


if __name__ == "__main__":
    unittest.main()
