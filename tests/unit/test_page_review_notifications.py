"""Targeted guard for page-review row 4: the signed-out notifications gate.

Measured live at 1440 and 390: main.innerText was 61 chars, there was no h1,
and the only affordance was a bare text link. The spec allows exactly two
notification kinds (feature_removed, complaint_rejected), so the gate must say
those rather than inventing votes/replies activity.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "misc.rs"


def anonymous_gate():
    text = RS.read_text()
    start = text.index("let body = if reader.is_none()")
    end = text.index("} else {", start)
    return text[start:end]


class TestNotificationsAnonymousGate(unittest.TestCase):
    def test_gate_has_a_heading_and_the_two_real_event_kinds(self):
        src = anonymous_gate()
        self.assertIn('"h1"', src, "the signed-out gate must have an h1")
        self.assertIn("Notifications", src)
        self.assertIn("removed", src)
        self.assertIn("complaint", src)

    def test_gate_uses_a_primary_button(self):
        src = anonymous_gate()
        self.assertIn("btn btn-primary", src, "the gate's sign-in must be a real button")
        self.assertIn("/login", src)

    def test_gate_does_not_claim_out_of_scope_events(self):
        src = anonymous_gate().lower()
        for invented in ("votes", "comments", "rank changes", "replies", "mentions"):
            self.assertNotIn(invented, src)

    def test_gate_button_has_a_44px_tap_target(self):
        css = (ROOT / "crates" / "web" / "assets" / "css" / "style.css").read_text()
        self.assertRegex(
            css,
            r"\.empty-state\s+\.btn\s*\{[^}]*min-height:\s*44px",
            "the gate's sign-in button must be at least 44px tall",
        )


if __name__ == "__main__":
    unittest.main()
