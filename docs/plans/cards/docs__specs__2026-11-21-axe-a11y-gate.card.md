# docs/specs/2026-11-21-axe-a11y-gate.md — plan card

Source: `docs/specs/2026-11-21-axe-a11y-gate.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

No explicit file paths were recorded in the source document.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

# Spec: axe-core WCAG 2.1 AA route gate
The 2026-11-20 sweep estimated contrast and tap targets but did not run a real accessibility engine. A visual pass cannot prove WCAG 2.1 AA, and a gate that cannot fail is decoration.
- Wire the result into the repository gate and record any real violation with its rule id and nodes.
- axe-core is vendored locally so the gate has no network dependency.
- Public-host DOM probe confirms the live theme scheme changes computed colours and the gate line is recorded verbatim.

## RED/GREEN evidence

No RED/GREEN evidence was recorded in the source document.
