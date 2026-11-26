# docs/specs/auth-and-portfolio-import.md — plan card

Source: `docs/specs/auth-and-portfolio-import.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

The `api_tokens` table exists in the schema (`0001_init.sql:12`) and **nothing
### 1.5 New migration `0002_auth.sql`
`sqlite` migration: the repo applies `0001_init.sql` on boot via `db.Migrate`.

## Copy-pasteable code / commands

POST /api/v1/projects              -> 401
POST /api/v1/projects/1/features   -> 401
GET  /api/v1/projects/1/priorities -> 401   <- the feature ranking
GET  /api/v1/projects              -> 200   (list works)
GET  /api/v1/projects/1/features   -> 200   (list works)
GET  /api/v1/search?q=x            -> 200

// internal/httpapi/handlers.go:521
func getActorID(r *http.Request) int64 {
    actor := r.Context().Value("actor_id")
    if a, ok := actor.(int64); ok { return a }
    return 0
}

r.Use(securityHeaders)
r.Use(rateLimit)
r.Use(middleware.RequestID)
r.Use(middleware.RealIP)
r.Use(middleware.Recoverer)

## Verification command and expected output

`getActorID(r) == 0` guard fails closed. The tests pass because
- reading priorities to seed or verify the ranking — 401
- **Not claim a state I did not verify.** Each entry records what was measured.
   the regression gate for the above.

## RED/GREEN evidence

No RED/GREEN evidence was recorded in the source document.
