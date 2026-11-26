"""Targeted guard for page-review signed-in row 1: account/sign-out nav targets.

Measured live on signed-in home: account link 107x61px at 1440 (name wrapped),
44x120px at 390; Sign out 50px at 1440 and 31px at 390; 0 document overflow.
The account link deliberately goes to /projects (no account page in this build),
so only geometry changes.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
JS = ROOT / "crates" / "web" / "assets" / "js" / "session.js"


class TestSignedInNavTargets(unittest.TestCase):
    def test_account_and_signout_have_44px_nowrap_targets(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.site-nav \[data-auth-link\],\s*\.site-nav \.nav-signout\s*\{[^}]*min-height:\s*44px[^}]*white-space:\s*nowrap")

    def test_account_destination_unchanged(self):
        js = JS.read_text()
        self.assertIn("var ACCOUNT_HREF = '/projects';", js)
        self.assertIn("link.title = 'Signed in as '", js)


if __name__ == "__main__":
    unittest.main()
