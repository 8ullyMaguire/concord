"""Targeted guard for page-review row 3: /register must use its own shipped auth styles.

The auth stylesheet was dead on both auth pages. Measured live on /register at
1440px: three inputs 1120x21, submit 1120x21 grey, no h1. The candidate DOM,
injected into the live page, took the inputs to 350x46 and the submit to
350x44 in the same indigo used by /login after row 2.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "misc.rs"


def register_source():
    text = RS.read_text()
    start = text.index("pub async fn register")
    end = text.index("pub async fn finder", start)
    return text[start:end]


class TestRegisterUsesShippedAuthStyles(unittest.TestCase):
    def test_register_markup_uses_the_auth_classes(self):
        src = register_source()
        for cls in ("auth-page", "auth-card", "auth-title", "auth-label",
                    "auth-input", "auth-hint", "auth-submit"):
            self.assertIn(cls, src, f"register markup must emit {cls}")
        self.assertIn('"h1"', src, "register page must have an h1, not only an h2")
        self.assertIn("btn btn-primary auth-submit", src)

    def test_reg_three_fields_keep_their_ids(self):
        src = register_source()
        for field_id in ("reg-username", "reg-display", "reg-password"):
            self.assertIn(field_id, src)


if __name__ == "__main__":
    unittest.main()
