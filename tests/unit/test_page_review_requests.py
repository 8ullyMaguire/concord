"""Targeted guard for page-review row 25: the requests index had no heading at all.

Measured live at 1440/390: 0 h1/h2/h3 in main, 230 chars of main text,
empty state `📋 / No requests here / A request states a need…`, 0 actions,
0 document overflow. The JS mount is retained; a server-rendered h1 is added
outside it so it survives the script's replaceChildren.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "detail.rs"
JS = ROOT / "crates" / "web" / "assets" / "js" / "requests-index.js"


def requests_source():
    text = RS.read_text()
    start = text.index("pub async fn requests(")
    try:
        end = text.index("pub async fn ", start + len("pub async fn requests("))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestRequestsHeading(unittest.TestCase):
    def test_page_has_a_server_rendered_h1(self):
        src = requests_source()
        h1 = src.index('<h1 class="page-title">Requests</h1>')
        mount = src.index('"requests-root"')
        self.assertLess(h1, mount)

    def test_mount_and_script_remain(self):
        src = requests_source()
        self.assertIn('"requests-root"', src)
        self.assertIn("requests-index.js", src)
        self.assertIn("requests::by_project", src)
        js = JS.read_text()
        self.assertIn("No requests here", js)


if __name__ == "__main__":
    unittest.main()
