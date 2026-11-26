"""Targeted guard for page-review row 32: the audit filter bar had sub-44px controls.

Measured live at 1440/390: two selects 19px, search input 21px, Apply button
32px; 50 rows, summary `Showing 50 of 898 entries — the filter excluded 848`,
no pager controls, table inside `.table-scroll` with overflow-x:auto
(scrollWidth 545 / clientWidth 350 at 390), 0 document overflow.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
JS = ROOT / "crates" / "web" / "assets" / "js" / "audit.js"


class TestAuditControls(unittest.TestCase):
    def test_filter_controls_have_44px_targets(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#audit-root \.audit-controls select\s*\{[^}]*min-height:\s*44px")
        self.assertRegex(css, r"#audit-root \.audit-controls input\s*\{[^}]*min-height:\s*44px")
        self.assertRegex(css, r"#audit-root \.audit-controls \.btn\s*\{[^}]*min-height:\s*44px")

    def test_filter_and_count_logic_untouched(self):
        js = JS.read_text()
        for frag in ("Showing ", "audit-controls", "table-scroll", "filtered"):
            self.assertIn(frag, js)


if __name__ == "__main__":
    unittest.main()
