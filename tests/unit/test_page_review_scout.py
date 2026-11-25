"""Targeted guard for page-review row 5: /scout's seed form and capability copy.

Measured live at both widths: one form (the old duplicate wizard is gone), but
the textarea was 201x78 inside a 1120px form, its label rendered below it, the
submit was 60x21 native grey, and the count read "18 capability(ies)". The
candidate reuses the site's existing .field/.textarea/.input/.btn classes.
"""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "top.rs"
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"


def scout_source():
    text = RS.read_text()
    start = text.index("pub async fn scout")
    try:
        end = text.index("pub async fn ", start + len("pub async fn scout"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestScoutSeedForm(unittest.TestCase):
    def test_capability_count_is_pluralised(self):
        src = scout_source()
        self.assertNotIn("capability(ies)", src)
        self.assertIn("capabilities", src)

    def test_seed_form_reuses_the_site_form_classes(self):
        src = scout_source()
        for frag in ('class="field"', 'class="textarea"',
                     'class="input"', 'btn btn-primary',
                     'for="scout-seed-text"', 'for="scout-exclude"'):
            self.assertIn(frag, src, f"scout seed form must emit {frag}")

    def test_seed_button_has_a_44px_tap_target(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#scout-seed-form\s+\.btn\s*\{[^}]*min-height:\s*44px")


if __name__ == "__main__":
    unittest.main()
