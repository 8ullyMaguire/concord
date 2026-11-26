"""Targeted guard for page-review row 33: settings controls were 39–41px and buttons 32–34px.

Measured live at 390px: 34 visible inputs/selects (31 at 41px, 3 at 39px),
eight sampled buttons at 32/34px, sticky Save charter at y=804 (visible in the
844px viewport); 0 document overflow. Fix is scoped to #settings-root;
FIELD_HELP, charter values and JS are unchanged.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
JS = ROOT / "crates" / "web" / "assets" / "js" / "settings.js"


class TestSettingsTargets(unittest.TestCase):
    def test_fields_have_44px_targets(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#settings-root input,\s*#settings-root select,\s*#settings-root textarea\s*\{[^}]*min-height:\s*44px")

    def test_buttons_have_44px_targets(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#settings-root \.btn\s*\{[^}]*min-height:\s*44px")

    def test_help_and_actions_remain(self):
        js = JS.read_text()
        self.assertIn("FIELD_HELP", js)
        self.assertIn("charter-actions", js)
        self.assertIn("All changes saved", js)


if __name__ == "__main__":
    unittest.main()
