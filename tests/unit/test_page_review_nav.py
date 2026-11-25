"""Targeted guard for page-review row 1: decorative nav labels must not paint on a phone.

The 2026-11-20 audit grouped nine nav links under EXPLORE / COMMUNITY labels. In the
live page at 390px those labels are decorative spans: EXPLORE painted at x=-71 and
COMMUNITY overlapped the 36px brand tile. The groups keep their aria-labels, so the
labels can be hidden at phone width without losing navigation semantics.
"""

import re
import unittest
from pathlib import Path

CSS = Path(__file__).resolve().parents[2] / "crates" / "web" / "assets" / "css" / "style.css"


class TestPhoneNavGroupLabels(unittest.TestCase):
    def test_group_labels_hidden_at_phone_width(self):
        css = CSS.read_text()
        self.assertRegex(
            css,
            r"@media\s*\(max-width:\s*720px\)\s*\{"
            r"[^}]*\.site-nav\s+\.nav-group-label[^}]*display:\s*none",
            "phone-width CSS must hide the decorative nav group labels",
        )


if __name__ == "__main__":
    unittest.main()
