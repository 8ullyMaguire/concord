"""Guard for the contribute queue page: heading, ranked rows, claim controls and lease copy.

The page is now the contributor queue rendered from `concord_db::contributor_queue::queue`:
ranked cards, a people-first explanation, and a claim button for signed-in readers (a link to
sign in otherwise). The empty state keeps the phrase the page-review probe looks for.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RS = ROOT / "crates" / "web" / "src" / "misc.rs"


def contribute_source():
    text = RS.read_text()
    start = text.index("pub async fn contribute")
    try:
        end = text.index("pub async fn ", start + len("pub async fn contribute"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestContributeQueue(unittest.TestCase):
    def test_page_has_a_heading(self):
        src = contribute_source()
        self.assertIn('"page-eyebrow"', src)
        self.assertIn('"h1"', src)

    def test_page_renders_ranked_queue_cards(self):
        src = contribute_source()
        self.assertIn("contributor_queue::queue", src)
        self.assertIn('"data-queue-item"', src)
        self.assertIn('"data-queue-claim"', src)
        self.assertIn('"data-queue-kind"', src)
        self.assertIn("previously_claimed", src)
        self.assertIn("Claim for {} days", src)

    def test_page_explains_ranking_and_lease(self):
        src = contribute_source()
        self.assertIn("who it helps most", src)
        self.assertIn("14-day lease", src)
        self.assertIn("lease", src)

    def test_v2_surfaces_leases_preferences_and_complaints(self):
        src = contribute_source()
        self.assertIn("active_leases", src)
        self.assertIn("contributor-preferences", src)
        self.assertIn("retention", src)
        self.assertIn("complaint", src)

    def test_signed_out_gets_a_sign_in_link_and_empty_state_phrase(self):
        src = contribute_source()
        self.assertIn('"/login"', src)
        self.assertIn("No project is offering work right now", src)
        self.assertIn("rows", src)

    def test_script_asset_is_embedded(self):
        src = contribute_source()
        self.assertIn("contribute-queue.js", src)


if __name__ == "__main__":
    unittest.main()
