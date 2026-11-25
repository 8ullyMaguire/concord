"""Targeted guard for page-review row 20: the roadmap create form was undersized.

Measured live at both widths: 0 milestones, 0 features in milestones, 0 open,
0 shipped, 1 empty-state paragraph; title input 185x21, date input 124x24,
'Create milestone' button 138x32 with grey `.btn` styling, overflow 0. Keep the
form and its JS hooks; give all three controls 44px targets and make the sole
create action use the site's primary colour.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
JS = ROOT / "crates" / "web" / "assets" / "js" / "milestones.js"
RS = ROOT / "crates" / "web" / "src" / "project.rs"


def roadmap_source():
    text = RS.read_text()
    start = text.index("pub async fn roadmap(")
    try:
        end = text.index("pub async fn ", start + len("pub async fn roadmap("))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestRoadmapCreateForm(unittest.TestCase):
    def test_inputs_have_a_44px_target(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.ms-create input\s*\{[^}]*min-height:\s*44px")

    def test_create_button_is_primary_and_44px(self):
        css = CSS.read_text()
        m = re_search = __import__("re").search(
            r"\.ms-create button\[type=submit\]\s*\{([^}]*)\}", css
        )
        self.assertIsNotNone(m)
        self.assertRegex(m.group(1), r"min-height:\s*44px")
        self.assertRegex(m.group(1), r"background:\s*var\(--indigo\)")

    def test_hooks_remain(self):
        src = roadmap_source()
        self.assertIn('id="roadmap"', src)
        js = JS.read_text()
        for frag in ("ms-create", "Milestone title", "target_date", "No milestones yet"):
            self.assertIn(frag, js)


if __name__ == "__main__":
    unittest.main()
