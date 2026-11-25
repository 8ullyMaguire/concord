"""Targeted guard for page-review row 24: document search/actions were 37–40px.

Measured live at 390px: search input 350x37, `Copy markdown` 133x40 and
`Back to project` 134x40; document overflow 0 (baseline's 241px is fixed);
code blocks live in `.md-code` with overflow-x:auto, scrollWidth 633 /
clientWidth 348, so they are reachable. No duplicate document list entries.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
RS = ROOT / "crates" / "web" / "src" / "project.rs"


class TestDocumentTargets(unittest.TestCase):
    def test_search_input_is_44px(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.doc-search \.input\s*\{[^}]*min-height:\s*44px")

    def test_reader_actions_are_44px(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.doc-head \.detail-actions \.btn\s*\{[^}]*min-height:\s*44px")

    def test_mounts_remain(self):
        src = RS.read_text()
        for frag in ("doc-search-input", "project-documents", "documents.js"):
            self.assertIn(frag, src)


if __name__ == "__main__":
    unittest.main()
