"""Targeted guard for page-review row 21: criteria controls were 13–32px tall.

Measured live after consent at 1440/390: 2 checkboxes 13x13, a 183x32 rank
button, save fields 185x21 and a 153x32 button, create fields 185x21, a
111x19 select and a 68x32 button. Document overflow 0. Base-line defects fixed:
no 241px overflow and the sub-nav has separators; h1 is still bare `concord`.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
JS = ROOT / "crates" / "web" / "assets" / "js" / "criteria.js"


class TestCriteriaTargets(unittest.TestCase):
    def test_text_fields_and_selects_are_44px(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#criteria-root \.crit-save input\s*\{[^}]*min-height:\s*44px")
        self.assertRegex(css, r"#criteria-root \.crit-create input\s*\{[^}]*min-height:\s*44px")
        self.assertRegex(css, r"#criteria-root \.crit-create select\s*\{[^}]*min-height:\s*44px")

    def test_buttons_and_check_rows_are_44px(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#criteria-root \.crit-actions \.btn\s*\{[^}]*min-height:\s*44px")
        self.assertRegex(css, r"#criteria-root \.crit-save \.btn\s*\{[^}]*min-height:\s*44px")
        self.assertRegex(css, r"#criteria-root \.crit-create \.btn\s*\{[^}]*min-height:\s*44px")
        self.assertRegex(css, r"#criteria-root \.crit-check\s*\{[^}]*min-height:\s*44px")

    def test_criteria_hooks_remain(self):
        js = JS.read_text()
        for frag in ("criteria-root", "crit-create", "crit-save", "crit-actions", "crit-check"):
            self.assertIn(frag, js)


if __name__ == "__main__":
    unittest.main()
