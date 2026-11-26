# docs/specs/completion-pass-spec.md — plan card

Source: `docs/specs/completion-pass-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

**Method:** `docs/REMAINING.md` §11.4 claims "no other endpoint has a handler and no
| the e2e suites a directory run collects | `python3 -m pytest tests/e2e --collect-only -q` | **152 of 210 tests, 8 of 13 files** |
`grep -rin similar` over `assets/js`, `templates/`, `tests/` returns the route
## 4. `pytest tests/e2e` silently skips 5 of the 13 suites, and the gate cannot see it
$ python3 -m pytest tests/e2e --collect-only -q | tail -1
$ python3 -m pytest tests/e2e --collect-only -q | grep -oE 'tests/e2e/[a-z_0-9]+\.py' | sort -u | wc -l
- **The public origin running an old build.** `docs/REMAINING.md` §0. Not this repo's to
`docs/REMAINING.md` updated to the measured ones, both remotes pushed, `make deploy` run

## Copy-pasteable code / commands

$ curl -s '127.0.0.1:8006/api/v1/similar/feature/?text=search+returns+nothing' | head
  "similar": [{"kind":"feature","entity_id":222,"title":"**NO**","url":"/api/v1/features/222"}, ...]
$ curl -s -o /dev/null -w '%{http_code}' 127.0.0.1:8006/api/v1/features/222
404

$ python3 -m pytest tests/e2e --collect-only -q | tail -1
152 tests collected
$ python3 -m pytest tests/e2e --collect-only -q | grep -oE 'tests/e2e/[a-z_0-9]+\.py' | sort -u | wc -l
8

for suite in ("e2e_test.py", "finder_e2e.py", "project_panels_e2e.py",
                "harness_selftest_test.py"):
    assert suite in out, ...
assert total >= 88, ...

## Verification command and expected output

# Completion pass — the four surfaces that are built and unreachable
| every registered route | a throwaway `chi.Walk` test over `NewServer(...).Router()` | 173 routes, 94 GET |
page a person can open is `/projects/{slug}/features/{id}`. The store test that covers
2. **A gate that resolves the link, not one that checks it is non-empty.** For each of
   through the same test server, assert **200** and that the body names the entity.
## 4. `pytest tests/e2e` silently skips 5 of the 13 suites, and the gate cannot see it
directory-level run is, and it **reports a pass**.
The gate written for exactly this failure is blind to it:
    assert suite in out, ...
assert total >= 88, ...
while five suites stopped running. It is the same shape as the gate in the skill's own
2. The gate **globs the directory** and requires every `*_e2e.py` to appear in the
For each of the four: a test that fails today, the change, the test green, the gate
mutated and seen red, `make verify` and `make e2e` exit 0 with the counts in

## RED/GREEN evidence

3. Both halves proven red: remove a file from `python_files` (restore the current state)
For each of the four: a test that fails today, the change, the test green, the gate
mutated and seen red, `make verify` and `make e2e` exit 0 with the counts in
