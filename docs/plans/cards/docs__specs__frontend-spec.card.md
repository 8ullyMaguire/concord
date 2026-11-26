# docs/specs/frontend-spec.md — plan card

Source: `docs/specs/frontend-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

panel, added in §25 of `docs/REMAINING.md`: a feature's tags are the input §6.2's themes

## Copy-pasteable code / commands

/* Density: the board and tables are dense; a project page is not. */
--space-page: 2rem;        /* vertical rhythm on a content page */
--radius-card: 0.5rem;     /* every .card uses this */
--radius-pill: 999px;      /* every .badge and .tag-pill */
--shadow-card: 0 1px 2px rgb(15 23 42 / 0.06);
--shadow-raised: 0 4px 12px rgb(15 23 42 / 0.10);
--focus-ring: 0 0 0 2px var(--slate-50), 0 0 0 4px var(--indigo);

@media (prefers-color-scheme: dark) {
  :root { --indigo: #818cf8; --slate-100: #0f172a; /* …the ramp, inverted */ }
}

GET /api/v1/projects/{slug}/documents?kind=spec   → browse, grouped by kind
GET /api/v1/projects/{slug}/documents/{doc_id}    → one document
GET /api/v1/projects/{slug}/documents/search?q=   → search within the project
GET /api/v1/projects/{slug}/documents/kinds       → kind list with counts

## Verification command and expected output

    80 assertions                test-markdown.js, run with node
Measured in a browser against a 337 KB, 40-section document. The Go tests assert
Three of these shipped, and two of them were wrong on the first pass in ways
the failure mode generalises: **a stylesheet test proves a declaration exists, not
**Why the test runs the code.** Four attempts at a static check, and all four
4. Seeding the mount as unset. `aria-busy` comes from the template, so the test
   nothing and the test passed.
plainly, because a green harness that never executed the code under test looks
exactly like a passing test.
`aria-busy` contract and its test, and the two-tone button ring. Verified in a
It is a two-pass renderer — code spans, links and images are lifted into
pass mangles `**` inside a code span, which is extremely common in these
**Test coverage is the point here.** `test-markdown.js` runs 80 assertions with
comparison with its reason and **the weight it moved the ranking by**), *verify ranking* (§5.1's replay: whether the log reproduces every
Before that pass the table behind it (`feature_tags`) had no writer in the whole tree, so
pass — the WRITE path. `ConcordSession.instance().store(token, user)` and `.clear()`
test exists because this paragraph used to be aspirational: `auth.js` wrote the keys
What the pass did NOT sweep, so nobody reads this as done: several scripts still

## RED/GREEN evidence

   the one in the error path left three and the count passed.
   nothing and the test passed.
plainly, because a green harness that never executed the code under test looks
ten-step slate ramp for text and surfaces, and green/amber/red for state. Use
| state pill | `.badge` + `badge-green` / `badge-indigo` / `badge-amber` / `badge-red` / `badge-slate` |
- **HTML in markdown: stripped, not passed through.** These documents are
