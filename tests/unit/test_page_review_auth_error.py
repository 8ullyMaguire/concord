"""Targeted guard for the live sign-in failure: auth.js writes to #auth-error, but neither auth form rendered that node.

Measured live: clicking Sign in with a filled form produced POST /api/v1/auth/login
-> 401 {"code":"unauthenticated","error":"invalid credentials"} and no visible
message; document.getElementById('auth-error') was null. CSS for .auth-error
already exists, so the fix is one scoped node per form.
"""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MISC = ROOT / "crates" / "web" / "src" / "misc.rs"
AUTH = ROOT / "crates" / "web" / "assets" / "js" / "auth.js"


class TestAuthErrorTarget(unittest.TestCase):
    def test_both_forms_render_the_error_target_js_writes_to(self):
        src = MISC.read_text()
        self.assertEqual(src.count('("id", "auth-error")'), 2)
        self.assertIn('("role", "alert")', src)
        self.assertIn('("class", "auth-error")', src)

    def test_handler_and_copy_unchanged(self):
        js = AUTH.read_text()
        self.assertIn("Wrong username or password.", js)
        self.assertIn("el('auth-error')", js)


if __name__ == "__main__":
    unittest.main()
