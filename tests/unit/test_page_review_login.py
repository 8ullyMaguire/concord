"""Targeted guard for page-review row 2: /login must use its own shipped auth styles.

The CSS defines .auth-page/.auth-card/.auth-title/.auth-label/.auth-input/
.auth-hint/.auth-submit, but misc.rs emitted bare h2/label/input/button markup,
so every one of those rules was dead. Measured on the live page at 1440px:
input 1120x21, submit 1120x21 and grey (#efefef), no h1. Wiring the existing
classes in the candidate DOM took the input to 350x46 and the button to a
filled indigo 350x37; min-height brings the button to 44px.
"""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "misc.rs"
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"


def login_source():
    text = RS.read_text()
    start = text.index("pub async fn login")
    end = text.index("pub async fn register", start)
    return text[start:end]


class TestLoginUsesShippedAuthStyles(unittest.TestCase):
    def test_login_markup_uses_the_auth_classes(self):
        src = login_source()
        for cls in ("auth-page", "auth-card", "auth-title", "auth-label",
                    "auth-input", "auth-hint", "auth-submit"):
            self.assertIn(cls, src, f"login markup must emit {cls}")
        self.assertIn('"h1"', src, "login page must have an h1, not only an h2")
        self.assertIn("btn btn-primary auth-submit", src)

    def test_submit_has_a_44px_tap_target(self):
        css = CSS.read_text()
        self.assertRegex(
            css,
            r"\.auth-submit\s*\{[^}]*min-height:\s*44px",
            "the auth submit rule must give a 44px minimum tap target",
        )


if __name__ == "__main__":
    unittest.main()
