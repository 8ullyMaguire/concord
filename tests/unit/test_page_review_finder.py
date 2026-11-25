"""Targeted guard for page-review row 6: /finder's seed form and heading.

Measured live at both widths: no h1 in the page, seed input 185x21 native,
submit 97x30 native grey, and the copy said "frontend bundle". The candidate
reuses the site's existing .field/.input/.btn classes, as /scout now does.
"""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "misc.rs"
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"


def finder_source():
    text = RS.read_text()
    start = text.index("pub async fn finder")
    try:
        end = text.index("pub async fn ", start + len("pub async fn finder"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestFinderSeedForm(unittest.TestCase):
    def test_finder_has_a_page_heading(self):
        src = finder_source()
        self.assertIn('"h1"', src, "finder must have an h1, not only an h3")

    def test_seed_form_reuses_the_site_form_classes(self):
        src = finder_source()
        for frag in ('class="field"', 'class="input"', 'btn btn-primary',
                     'for="finder-seed-text"'):
            self.assertIn(frag, src, f"finder seed form must emit {frag}")

    def test_session_copy_does_not_leak_implementation_details(self):
        self.assertNotIn("frontend bundle", finder_source())

    def test_seed_button_has_a_44px_tap_target(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#finder-seed-form\s+\.btn\s*\{[^}]*min-height:\s*44px")


if __name__ == "__main__":
    unittest.main()
