"""Targeted guard for page-review row 9: /projects/new was a phantom project page.

Measured live at both widths: 13 project-section tabs pointing at /projects/new,
no h1, and create-form inputs 1120x21 with a 1120x21 grey submit. The candidate
removes the tabs at the route resolver and reuses the auth form classes.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SHELL = ROOT / "crates" / "web" / "src" / "shell.rs"
MISC = ROOT / "crates" / "web" / "src" / "misc.rs"


def tab_for_source():
    text = SHELL.read_text()
    start = text.index("pub fn tab_for")
    end = text.index("/// Whether the request", start)
    return text[start:end]


def new_project_source():
    text = MISC.read_text()
    start = text.index("pub async fn new_project")
    try:
        end = text.index("pub async fn ", start + len("pub async fn new_project"))
    except ValueError:
        end = len(text)
    return text[start:end]


class TestNewProjectPage(unittest.TestCase):
    def test_no_project_tabs_for_the_new_route(self):
        src = tab_for_source()
        self.assertIn('slug == "new"', src, "tab_for must not treat 'new' as a project slug")
        self.assertIn('slug == "{"', src, "the existing placeholder exclusion must remain")

    def test_page_has_an_h1(self):
        self.assertIn('"h1"', new_project_source())

    def test_create_form_uses_the_auth_classes(self):
        src = new_project_source()
        for frag in ('auth-label', 'auth-input', 'btn btn-primary auth-submit'):
            self.assertIn(frag, src, f"create form must emit {frag}")

    def test_intent_hook_is_untouched(self):
        src = new_project_source()
        self.assertIn('"intent-results"', src)
        self.assertIn('"create-status"', src)

    def test_create_form_is_not_a_full_page_field(self):
        css = (ROOT / "crates" / "web" / "assets" / "css" / "style.css").read_text()
        self.assertRegex(css, r"#create-form\s*\{\s*max-width:\s*26rem")


if __name__ == "__main__":
    unittest.main()
