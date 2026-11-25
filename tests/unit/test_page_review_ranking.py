"""Targeted guard for page-review row 19: the ranking table scrolls sideways on phones.

Measured live after hydration: 1 table, 50 rows, 1..50 contiguous, 50/50 rows
'under-tested', all 50 ratings 1500 and 0 votes, `.table-scroll` overflow-x auto
with scrollWidth 528 / clientWidth 350 at 390px, document overflow 0. The table
is reachable, but the screenshot shows no visible scroll affordance. A short
scoped hint is added for phone widths only; table data and markup untouched.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
MISC = ROOT / "crates" / "web" / "src" / "misc.rs"


def ranking_source():
    text = MISC.read_text()
    start = text.index("pub async fn ranking(")
    try:
        end = text.index("pub async fn ", start + len("pub async fn ranking("))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestRankingScrollHint(unittest.TestCase):
    def test_hint_is_rendered_by_the_ranking_page(self):
        src = ranking_source()
        self.assertIn('class="table-scroll-hint"', src)
        self.assertIn("scrolls sideways", src)

    def test_hint_is_phone_only(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.table-scroll-hint\s*\{\s*display:\s*none")
        self.assertRegex(css, r"@media\s*\(max-width:\s*720px\)[\s\S]{0,400}\.table-scroll-hint\s*\{\s*display:\s*block")

    def test_table_hooks_remain(self):
        src = ranking_source()
        for frag in ('id="ranking-root"', "ranking.js", "Cast more votes"):
            self.assertIn(frag, src)


if __name__ == "__main__":
    unittest.main()
