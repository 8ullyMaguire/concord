"""Targeted guard for page-review row 31: milestone load errors had no way back.

Measured live at 1440/390: h1 `Milestone`, mount aria-busy=false with
`Could not load this milestone / No such API route.`, 204 chars of main text,
0 links outside nav, 0 overflow. The live build has no milestone-detail GET
route, so the API fix needs a deploy (not this branch). Add a local recovery
link to the roadmap in both error paths; no API/data changes.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
JS = ROOT / "crates" / "web" / "assets" / "js" / "milestones.js"
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"


class TestMilestoneRecovery(unittest.TestCase):
    def test_both_error_paths_get_a_roadmap_link(self):
        js = JS.read_text()
        helper = js.index("function errorWithRoadmap(")
        self.assertIn("/projects/' + encodeURIComponent(slug) + '/roadmap", js[helper:])
        self.assertEqual(js.count("errorWithRoadmap("), 3)  # definition + two calls

    def test_link_has_44px_target(self):
        css = CSS.read_text()
        self.assertRegex(css, r"#milestone \.empty-state a\s*\{[^}]*min-height:\s*44px")

    def test_generic_nginx_404_is_named_as_a_missing_milestone(self):
        js = JS.read_text()
        self.assertIn("No such milestone on this project", js)
        self.assertIn("No such API route.", js)

    def test_mount_and_ids_remain(self):
        js = JS.read_text()
        self.assertIn("getElementById('milestone')", js)
        self.assertIn("aria-busy", js)


if __name__ == "__main__":
    unittest.main()
