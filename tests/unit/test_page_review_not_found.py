"""Targeted guard for page-review row 34: the branded 404 had one 22px link.

Measured live at 1440/390: title `🐴 Not found — Concord` (22 chars), main 61
chars, h1 Not found, 9 nav links at 44px, one in-body `All projects` link at
22px, 0 document overflow. The bare monospace JSON baseline is fixed; the
project-specific sentence is deliberate privacy wording and stays.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LIB = ROOT / "crates" / "web" / "src" / "lib.rs"
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"


class TestNotFoundLinks(unittest.TestCase):
    def test_404_offers_projects_and_search_in_a_wrapped_row(self):
        src = LIB.read_text()
        self.assertIn('"There is no project at this address."', src)
        self.assertIn('("class", "notfound")', src)
        self.assertIn('("class", "notfound-links")', src)
        self.assertIn('("href", "/projects")', src)
        self.assertIn('("href", "/search")', src)

    def test_404_links_have_44px_targets(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.notfound-links \.btn\s*\{[^}]*min-height:\s*44px")


if __name__ == "__main__":
    unittest.main()
