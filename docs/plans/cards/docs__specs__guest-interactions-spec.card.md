# docs/specs/guest-interactions-spec.md — plan card

Source: `docs/specs/guest-interactions-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Companion: `docs/PLAN-guest.md` (the implementation plan and its per-step gates).
Related: `docs/concord-spec-r4.md` §6 (consensus), §8.1/§8.2 (roles and eligibility),
§9 (data model); `docs/specs/consensus-page-spec.md`, `docs/specs/frontend-spec.md`.
divides by; see §23.11 of `docs/REMAINING.md` for the sweep and the criteria-vote reasoning.)
## 5. Data model — migration `0027_guest_interactions.sql`
The plan (`docs/PLAN-guest.md`) carries the commands. Every row below names a test that
| the fold is REACHABLE from the browser | e2e `guest_e2e.py::test_the_guest_identities_work_survives_registration` (drives the real form) and `tests/e2e/guest_ui_mutants.py` (5 consent.js + 2 auth.js mutants, 7/7 killed) |
says so (docs/REMAINING.md §23.6).

## Copy-pasteable code / commands

MAU = SELECT COUNT(DISTINCT actor_id) FROM audit_log
      WHERE actor_id IS NOT NULL AND actor_id > 0 AND created_at >= ?   -- now - 30d

ALTER TABLE users ADD COLUMN is_guest INTEGER NOT NULL DEFAULT 0;
ALTER TABLE users ADD COLUMN consented_at REAL;             -- NULL = not accepted yet
CREATE INDEX IF NOT EXISTS idx_audit_actor_created ON audit_log(actor_id, created_at);
CREATE INDEX IF NOT EXISTS idx_users_is_guest ON users(is_guest);

## Verification command and expected output

Each claim is checkable on its own, and each is checked by a named test in the plan. A claim
  enough to ask people to sign up", and counting the guests themselves would make the gate
load-bearing against CSRF and has a test. Minting guest identity into a cookie would delete that
### D2 — Consent is a gate, and it is a cookie because it is a gate
| `POST /api/v1/consent` | it is the gate's own door |
The 48 columns are enumerated in the plan, and the plan's list is held by a completeness test:
(`consent_required`). That is a UI courtesy, not the gate: the server is the authority, and the
meaning and every existing test keeps passing.
| method | path | gate | purpose |
| `POST` | `/api/v1/consent` | none (the gate's door) | accept the notice; sets the cookie, stamps the actor |
The plan (`docs/PLAN-guest.md`) carries the commands. Every row below names a test that
| claim | test |

## RED/GREEN evidence

The last row exists because the Go suite was green while the fold was unreachable: `auth.js`
