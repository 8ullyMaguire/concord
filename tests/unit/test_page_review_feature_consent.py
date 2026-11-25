"""Targeted guard for page-review row 29: the red consent bar duplicated the cookie notice.

Measured live at 390px: `#concord-message` (text `cookies must be accepted
before interacting with this site`) 71px at y=0, `.cookie-notice` 116px at
y=71, global nav pushed to y=188; 2 h1s, 0 overflow. Both say interactions
are off. Suppress only that one courtesy bar while the notice is visible;
server enforcement and other messages stay untouched.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
JS = ROOT / "crates" / "web" / "assets" / "js" / "consent.js"


class TestConsentBar(unittest.TestCase):
    def test_duplicate_consent_bar_is_suppressed(self):
        js = JS.read_text()
        start = js.index("function tell(")
        guard = js.index("message === CONSENT_REQUIRED", start)
        lookup = js.index("getElementById('concord-message')", start)
        self.assertLess(guard, lookup)
        self.assertIn(".cookie-notice", js[guard:lookup])

    def test_enforcement_stays(self):
        js = JS.read_text()
        self.assertIn("var CONSENT_REQUIRED =", js)
        self.assertIn("code: 'consent_required'", js)
        self.assertIn("originalFetch", js)


if __name__ == "__main__":
    unittest.main()
