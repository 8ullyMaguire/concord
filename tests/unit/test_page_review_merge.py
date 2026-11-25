"""Targeted guard for page-review row 23: merge form overflowed 87px at 390px.

Measured live: `.form-grid` computed grid-template-columns 453px inside a
350px form because the feature select's longest option sets min-content width;
document overflow 87px at 390px, 0 at 1440px. Controls measured 19/21/26/32px.
Form ids, names, options and submit handler stay untouched.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
JS = ROOT / "crates" / "web" / "assets" / "js" / "merge.js"


class TestMergeForm(unittest.TestCase):
    def test_form_track_cannot_exceed_its_container(self):
        css = CSS.read_text()
        self.assertRegex(css, r"@media\s*\(max-width:\s*860px\)\s*\{\s*#merge-create-form\s*\{[^}]*grid-template-columns:\s*minmax\(0,\s*1fr\)")
        self.assertRegex(css, r"#merge-create-form select\s*\{[^}]*min-width:\s*0")

    def test_controls_have_44px_targets(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#merge-create-form select\s*\{[^}]*min-height:\s*44px")
        self.assertRegex(css, r"#merge-create-form input\s*\{[^}]*min-height:\s*44px")
        self.assertRegex(css, r"#merge-create-form button\[type=submit\]\s*\{[^}]*min-height:\s*44px")

    def test_js_hooks_remain(self):
        js = JS.read_text()
        for frag in ("merge-create-form", "merge-feature", "merge-title", "merge-notice"):
            self.assertIn(frag, js)


if __name__ == "__main__":
    unittest.main()
