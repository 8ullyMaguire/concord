# docs/ROADMAP-guest-trust-governance.md — plan card

Source: `docs/ROADMAP-guest-trust-governance.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

- **the estate's reference for GS-1 … GS-3**: `docs/specs/guest-interactions-spec.md` and `docs/PLAN-guest.md` already specify guest-as-real-user (`is_guest`, `password_hash=''`), `consented_at`, the audit-log MAU read, the server-side consent gate, and the schema-driven fold — with `CONCORD_GUEST_MAU_LIMIT` defaulting to 1000
- `reputation` (131), `trust_level` (17), `is_moderator` (12) exist; `docs/specs/membership-and-voting.md` covers membership and quorum

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

- **the estate's reference for GS-1 … GS-3**: `docs/specs/guest-interactions-spec.md` and `docs/PLAN-guest.md` already specify guest-as-real-user (`is_guest`, `password_hash=''`), `consented_at`, the audit-log MAU read, the server-side consent gate, and the schema-driven fold — with `CONCORD_GUEST_MAU_LIMIT` defaulting to 1000
ordering: consent first, because the guest identity *is* a cookie and the gate has to exist before
Every step needs a test that fails without it, and the numbers belong in this file when they
test that would pass for the wrong reason to be written, and killed, on purpose.

## RED/GREEN evidence

No RED/GREEN evidence was recorded in the source document.
