"""Targeted guard for page-review row 7: /search's two inputs were unexplained.

Measured live at both widths: one form, one visible label ("Search projects"),
an unlabelled tag input, and no sentence saying how the two combine. The
candidate adds an accessible name to the tag field and one visible hint.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "top.rs"


def search_source():
    text = RS.read_text()
    start = text.index("pub async fn search")
    try:
        end = text.index("pub async fn ", start + len("pub async fn search"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestSearchFormExplanation(unittest.TestCase):
    def test_tag_input_has_an_accessible_name(self):
        src = search_source()
        self.assertIn('("aria-label", "Tag filter")', src)

    def test_form_explains_how_the_two_inputs_combine(self):
        src = search_source()
        self.assertIn('class", "form-hint"', src)
        self.assertIn("narrows", src)

    def test_original_search_field_is_untouched(self):
        src = search_source()
        self.assertIn('("id", "q")', src)
        self.assertIn('("name", "q")', src)


if __name__ == "__main__":
    unittest.main()
