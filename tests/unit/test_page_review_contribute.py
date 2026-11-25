"""Targeted guard for page-review row 14: /contribute had no heading and no grouping.

Measured live at both widths: title `🐴 Contribute — Concord` (23 chars), 0 h1
and 0 eyebrows, 40 flat work-item rows, 0 status pills; main 1187px at 1440
and 2441px at 390, overflow 0. The candidate adds the shared page-head and
groups the same 40 rows under their project with a pluralised count.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "misc.rs"


def contribute_source():
    text = RS.read_text()
    start = text.index("pub async fn contribute")
    try:
        end = text.index("pub async fn ", start + len("pub async fn contribute"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestContributeHeadAndGroups(unittest.TestCase):
    def test_page_has_a_heading(self):
        src = contribute_source()
        self.assertIn('"page-eyebrow"', src)
        self.assertIn('"h1"', src)

    def test_rows_are_grouped_by_project(self):
        src = contribute_source()
        self.assertIn("grouped", src)
        self.assertIn('body.open("h2"', src)
        self.assertIn('"rows"', src)

    def test_no_pluralisation_template(self):
        self.assertNotIn("item(s)", contribute_source())

    def test_links_and_cap_remain(self):
        src = contribute_source()
        self.assertIn("/projects/{slug}/board", src)
        self.assertIn("take(24)", src)
        self.assertIn(">= 40", src)


if __name__ == "__main__":
    unittest.main()
