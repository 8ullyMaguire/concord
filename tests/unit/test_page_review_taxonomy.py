"""Targeted guard for page-review row 10: /taxonomy's public lede and chip targets.

Measured live at both widths: 42 server-rendered chips, unique labels, IDs and
duplicates already gone from the cloud (the 2026-11-20 findings are fixed), but
the lede read "42 distinct ratified tag(s) from 68 rows" and the cloud chips
were 32-36px tall on a phone.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "top.rs"
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"


def taxonomy_source():
    text = RS.read_text()
    start = text.index("pub async fn taxonomy")
    try:
        end = text.index("pub async fn ", start + len("pub async fn taxonomy"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestTaxonomyLedeAndChips(unittest.TestCase):
    def test_lede_has_no_pluralisation_template(self):
        src = taxonomy_source()
        self.assertNotIn("tag(s)", src)
        self.assertIn("entries", src)

    def test_cloud_chips_have_a_44px_tap_target(self):
        css = CSS.read_text()
        self.assertRegex(
            css,
            r"\.tags\[data-cloud=\"1\"\] a\s*\{[^}]*min-height:\s*44px",
            "taxonomy cloud chips must be at least 44px tall",
        )

    def test_dedupe_and_counts_remain(self):
        src = taxonomy_source()
        self.assertIn("display_name", src)
        self.assertIn("tag-count", src)


if __name__ == "__main__":
    unittest.main()
