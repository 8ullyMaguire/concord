# docs/specs/2026-11-19-step9-e2e-ratchet-spec.md — plan card

Source: `docs/specs/2026-11-19-step9-e2e-ratchet-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

- `tests/e2e/*_e2e.py`: 29 suites.
- `scripts/gate.sh` names 8 in its live loop (`project_panels`, `feature`, `board`, `documents`, `requests`,
- `tests/e2e/harness_selftest_test.py:150` records `RECORDED_UNRUN = 21`, and its own docstring says four suites were
1. Wire the 21 unwired suites into `scripts/gate.sh`'s live loop, one per commit, in dependency order.
1. `grep -c 'RECORDED_UNRUN = ' tests/e2e/harness_selftest_test.py` → the number falls 21 → 0 across the row.
3. `python3 -m pytest tests/e2e/harness_selftest_test.py -q` (e2e venv) passes at each ratchet value.
4. Stamped deploy, live probes, CI green, docs/vault/handoff rewritten in place.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

- `scripts/gate.sh` names 8 in its live loop (`project_panels`, `feature`, `board`, `documents`, `requests`,
1. Wire the 21 unwired suites into `scripts/gate.sh`'s live loop, one per commit, in dependency order.
2. Drop `RECORDED_UNRUN` by exactly one in each commit that adds a suite, and record the suite name in the gate log.
4. End with 29 suites named in the gate, `RECORDED_UNRUN = 0`, and a full gate proving `suites: 29 · … passed`.
- Changing production behaviour to make a suite pass. A suite that fails against the built binary reveals a real
- D-125: keep one suite per commit, matching the roadmap. The commit message names the suite and the exact gate line.
  that is the binary the gate already builds in debug for smoke tests.
2. Gate log prints `suites: 29 · … passed` with no skipped suite.
4. Full gate, deploy, live probe, final docs.

## RED/GREEN evidence

4. End with 29 suites named in the gate, `RECORDED_UNRUN = 0`, and a full gate proving `suites: 29 · … passed`.
2. Gate log prints `suites: 29 · … passed` with no skipped suite.
4. Stamped deploy, live probes, CI green, docs/vault/handoff rewritten in place.
