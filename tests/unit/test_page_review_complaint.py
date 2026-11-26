"""Targeted guard for page-review row 30: complaint feature links were 26–51px.

Measured live at 390px: ten linked features under `#complaint-root .linked-list`,
first link 26px tall, others 51px when wrapped; 0 overflow. The impact meter is
labelled (`impact 7 out of 20, 35 percent of the maximum`) with a 35% fill, so
the baseline 'unlabeled chart' impression is not a DOM defect. Only the tap
targets change.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
JS = ROOT / "crates" / "web" / "assets" / "js" / "complaint.js"


class TestComplaintLinks(unittest.TestCase):
    def test_linked_feature_links_have_44px_targets(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#complaint-root \.linked-row a\s*\{[^}]*min-height:\s*44px")

    def test_meter_label_and_arithmetic_untouched(self):
        js = JS.read_text()
        self.assertIn("impact ' + score + ' out of 20", js)
        self.assertIn("sev * 2 + Math.min(freq || 0, 10)", js)
        self.assertIn("linked-list", js)


if __name__ == "__main__":
    unittest.main()
