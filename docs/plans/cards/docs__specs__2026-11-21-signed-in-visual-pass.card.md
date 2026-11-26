# docs/specs/2026-11-21-signed-in-visual-pass.md — plan card

Source: `docs/specs/2026-11-21-signed-in-visual-pass.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

- `scripts/parity/e2e_candidate.sh tests/e2e/signed_in_visual_e2e.py -q` passes with zero page errors.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

# Spec: signed-in visual pass (suggestion 1)
- Prove the signed-in state is real (signed-out gate disappears) and that the session is revoked afterwards.
- Targeted e2e suite only; never the full gate for iteration.
- Spec/plan first, then code, then one targeted suite, then one repository gate at the end.
- A signed-out baseline gate on `/notifications` is present; the same route with the minted session has no gate.
- Live browser probe on https://concord.polarisocial.xyz with a minted guest session confirms the same gate difference; the session is revoked afterwards.

## RED/GREEN evidence

No RED/GREEN evidence was recorded in the source document.
