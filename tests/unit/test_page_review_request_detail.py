"""Targeted guard for page-review row 26: missing request page had no heading or way back.

Measured live at 1440/390: title `🐴 concord: request — Concord` (29 chars),
main 147 chars (`concord` + tabs + `There is no request at this address.`),
0 h1/h2/h3, 0 links outside nav, 0 overflow. The page is a genuine 404 with an
honest sentence; the fix adds a page title and a back link outside #request-root
so requests.js's replaceChildren cannot remove them.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "detail.rs"
JS = ROOT / "crates" / "web" / "assets" / "js" / "requests.js"


def missing_source():
    text = RS.read_text()
    start = text.index("fn missing_request(")
    return text[start:text.index("/// `/projects/{slug}/lists`", start)]


class TestMissingRequest(unittest.TestCase):
    def test_missing_state_has_a_title(self):
        src = missing_source()
        title = src.index('<h1 class="page-title">Request not found</h1>')
        mount = src.index('"request-root"')
        self.assertLess(title, mount)

    def test_missing_state_has_a_back_link(self):
        src = missing_source()
        self.assertIn('btn btn-secondary missing-request-back', src)
        self.assertIn('/requests">Back to requests</a>', src)
        self.assertIn('NOT_FOUND', src)
        css = (ROOT / "crates" / "web" / "assets" / "css" / "style.css").read_text()
        self.assertRegex(css, r"\.missing-request-back\s*\{[^}]*min-height:\s*44px")

    def test_js_error_copy_untouched(self):
        js = JS.read_text()
        self.assertIn("There is no request at this address.", js)
        self.assertIn('class: "empty-state"', js)


if __name__ == "__main__":
    unittest.main()
