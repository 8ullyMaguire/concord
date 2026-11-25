"""Targeted guard for page-review row 18: the signed-in rank gate's links were 19px tall.

Measured live at both widths: h1 `Rank features · concord`, lede 185 chars,
0 `.rank-card`s, gate links `Sign in` 44x19 and `create one` 70x19, `See the
ranking` button 137x38, document overflow 0. The gate copy is already honest;
only its tap targets need the shared 44px rule.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CSS = ROOT / "crates" / "web" / "assets" / "css" / "style.css"
MISC = ROOT / "crates" / "web" / "src" / "misc.rs"


def rank_source():
    text = MISC.read_text()
    start = text.index("pub async fn rank(")
    try:
        end = text.index("pub async fn ", start + len("pub async fn rank("))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestRankGateTargets(unittest.TestCase):
    def test_gate_links_have_a_44px_target(self):
        css = CSS.read_text()
        self.assertRegex(
            css,
            r"#rank-root \.empty-state-description a\s*\{[^}]*min-height:\s*44px",
        )

    def test_head_button_uses_the_shared_rule(self):
        css = CSS.read_text()
        self.assertRegex(css, r"\.page-head \.btn\s*\{[^}]*min-height:\s*44px")

    def test_gate_and_hooks_remain(self):
        src = rank_source()
        for frag in ("rank-root", "rank-progress", "See the ranking", "One pair at a time"):
            self.assertIn(frag, src)


if __name__ == "__main__":
    unittest.main()
