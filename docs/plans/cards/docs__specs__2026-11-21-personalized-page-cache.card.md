# docs/specs/2026-11-21-personalized-page-cache.md — plan card

Source: `docs/specs/2026-11-21-personalized-page-cache.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

No explicit file paths were recorded in the source document.

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

The signed-in browser probe sometimes kept the signed-out `/notifications` gate after a valid session cookie was installed. All later probes showed `/auth/me 200` and a fresh first visit opens the page correctly; the differing factor is a previously cached anonymous HTML response. The live `/notifications` response has no `cache-control` header.
- Public host returns `cache-control: no-store` on `/notifications`; a signed-in browser still opens the page with no gate.

## RED/GREEN evidence

No RED/GREEN evidence was recorded in the source document.
