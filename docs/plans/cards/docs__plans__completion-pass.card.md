# docs/plans/completion-pass.md — plan card

Source: `docs/plans/completion-pass.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Implements `docs/specs/completion-pass-spec.md`. Written 2026-10-06, before any code.
/usr/bin/python3 -m pytest tests/e2e --collect-only -q | tail -1
### A2. The gate, in `tests/e2e/harness_selftest_test.py`
`tests/e2e/*_e2e.py`, requires **each** to appear in the collect output, and keeps a
out = subprocess.run([sys.executable, "-m", "pytest", "tests/e2e",
                     "so `pytest tests/e2e` reports a pass while skipping them: "
`docs/REMAINING.md` states, so the tracker cannot go stale the way it just did:
assert m, "docs/REMAINING.md no longer states an e2e count for this to check"
| add `tests/e2e/zz_probe_e2e.py` with one trivial test | FAIL, `zz_probe_e2e.py` not collected |
| change the count in `docs/REMAINING.md` by one | FAIL, measured vs stated |
### A3. `docs/REMAINING.md`
gains `taxonomy: /taxonomy`; `tests/e2e/taxonomy_e2e.py` (collected by name, now);

## Copy-pasteable code / commands

python_files = *_e2e.py e2e_test.py harness_selftest_test.py

/usr/bin/python3 -m pytest tests/e2e --collect-only -q | tail -1

suites = sorted(p.name for p in Path(__file__).parent.glob("*_e2e.py"))
assert suites, "no *_e2e.py suites found; this gate would check nothing"
...
out = subprocess.run([sys.executable, "-m", "pytest", "tests/e2e",
                      "--collect-only", "-q"], cwd=REPO, capture_output=True,
                     text=True, timeout=180).stdout
missing = [s for s in suites if s not in out]
assert not missing, ("these suites are not collected by a directory-level run -- they "
                     "match neither pytest's defaults nor pytest.ini's python_files, "
                     "so `pytest tests/e2e` reports a pass while skipping them: "
                     + ", ".join(missing))
counts = {s: int(re.search(rf"\b(\d+) tests? collected", out).group(1)) ... }

## Verification command and expected output

# Plan — completion pass
Implements `docs/specs/completion-pass-spec.md`. Written 2026-10-06, before any code.
1. **Run the Go test, never a grepless pipeline.** `node --check x.js && echo OK` prints
   OK for a file that does not parse. Check exit codes as integers.
2. **A gate is not done until it has been seen red.** Each workstream ends with a named
   is a false PASS, not a flake.
## WS-A — make the e2e collection gate measure the directory
Expected: `210 tests collected` (not `152`). Before the change: 152, from 8 files.
### A2. The gate, in `tests/e2e/harness_selftest_test.py`
per-file floor so a suite that collects one trivial test still fails:
assert suites, "no *_e2e.py suites found; this gate would check nothing"
assert not missing, ("these suites are not collected by a directory-level run -- they "
                     "so `pytest tests/e2e` reports a pass while skipping them: "
Also: the doc-number half. The same test asserts the total it measured equals the number
assert m, "docs/REMAINING.md no longer states an e2e count for this to check"
assert int(m.group(1)) == total, ...
assert int(m.group(2)) == len(suites), ...
Proving the gate red, three ways, each restored:
| mutation | expected |
| add `tests/e2e/zz_probe_e2e.py` with one trivial test | FAIL, `zz_probe_e2e.py` not collected |

## RED/GREEN evidence

2. **A gate is not done until it has been seen red.** Each workstream ends with a named
   mutation and the red output it produced.
Proving the gate red, three ways, each restored:
  case goes red.
page → red.
green `make e2e` that skipped five suites is the failure mode this whole plan exists to
put three more green-looking results on top of the same hole.
