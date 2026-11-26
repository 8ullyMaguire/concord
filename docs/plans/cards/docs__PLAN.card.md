# docs/PLAN.md — plan card

Source: `docs/PLAN.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

<!-- uniform-docs: current state -> docs/STATUS.md; repo-specific detail below is retained unchanged -->
> Current state is the single pointer in `docs/STATUS.md`. The list below is retained as repo-specific detail, not as a second status authority.
human). Work top to bottom; do not skip ahead. `docs/concord-spec-r4.md` is
2. **Governance invariants are not negotiable** (docs/ARCHITECTURE.md
   `docs/concord-spec-r4.md`; propose spec changes in `docs/QUESTIONS.md`.
   `docs/QUESTIONS.md` plus an ARCHITECTURE.md note. stdlib-first. The
7. **Unknowns and decisions you cannot make go to `docs/QUESTIONS.md`**
`docs/REMAINING.md`, which is gated, and this snapshot's are not)
  table and migration counts belong to `docs/REMAINING.md`; this snapshot cannot carry them, and
- `make verify` green on that date (the counts are in `docs/REMAINING.md`; a number written here
- **Revision 4 is tracked in `docs/PLAN-r4.md`** — arenas (R1), solutions
- Known issues, with reproductions: `docs/KNOWN-ISSUES.md`

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

1. **`make verify` must pass before every commit** (gofmt-clean, vet,
   "Governance invariants"). If a test seems easier without the quorum
   gate, the test is wrong.
   handler → store → SQL pattern, domain-error mapping, test setup via
- AC: API test covers the whole lifecycle incl. permission denials
- AC: table-driven API test producing all five results; a non-maintainer
- AC: gate matrix test (each transition × role × model); WIP overflow → 400.
  MR, `pr_merged` merges through the gate (409 with missing requirements
  when the gate fails), `pr_closed` rejects.
- AC: full gate test (quorum miss → 403, reviewer miss → 403, pass →
  shipped); webhook test with signed and unsigned payloads.
- AC: nesting + moderation permission test.
- AC: propose → quorum → accepted flow test; rejected entry stays
  instance at `git.polarisocial.xyz`; test with a fake provider via
  longer needed on tag write (trigger test).
| M0 skeleton (schema, ranking, governance, discovery, projects+search API, docs) | done | verified: make verify green, live smoke test |
- `make verify` green on that date (the counts are in `docs/REMAINING.md`; a number written here

## RED/GREEN evidence

| M0 skeleton (schema, ranking, governance, discovery, projects+search API, docs) | done | verified: make verify green, live smoke test |
- `make verify` green on that date (the counts are in `docs/REMAINING.md`; a number written here
