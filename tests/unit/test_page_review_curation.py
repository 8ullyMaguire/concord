"""Targeted guard for page-review row 12: /curation's public notice overstated its state.

Measured live at both widths: h1 count 0, notice "2 item(s) are waiting for a curator."
while the two loaded cards are both `ACT · FEATURE.REJECT · APPLIED`; the API
returns `unvoted=1` rows from the same all-states read. A precise notice and a
heading are the smallest honest fix.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "misc.rs"


def curation_source():
    text = RS.read_text()
    start = text.index("pub async fn curation")
    try:
        end = text.index("pub async fn ", start + len("pub async fn curation"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestCurationNotice(unittest.TestCase):
    def test_no_waiting_claim(self):
        src = curation_source()
        self.assertNotIn("waiting for a curator", src)
        self.assertNotIn("item(s)", src)

    def test_notice_names_the_log(self):
        self.assertIn("curation log", curation_source())

    def test_page_has_a_heading(self):
        src = curation_source()
        self.assertIn('"page-eyebrow"', src)
        self.assertIn('"h1"', src)

    def test_queue_hooks_are_untouched(self):
        src = curation_source()
        for sid in ("curation-root", "curation-list", "curation-status", "curation-more"):
            self.assertIn(sid, src)


if __name__ == "__main__":
    unittest.main()
