# Contributor queue v2 — reminders, visibility, preferences and measurement

**Status:** implementing 2026-12-20. Builds on `docs/specs/contributor-queue-spec.md`.

## Scope (one pass over the follow-up list)

1. **Per-project lease length** — `projects.claim_lease_days` (default 14, 1..=90), set by a
   maintainer through `PUT /api/v1/projects/{slug}/lease-days`, read by `GET` on the same path.
   Claims and renewals use the owning project's value.
2. **Expiry reminders** — live claims (feature and complaint) expiring within 3 days get one
   notification (`work_item_lease_expiring` / `complaint_claim_expiring`) before they lapse.
   `reminded_at` makes the reminder idempotent. Sweep runs lazily on queue/claim reads and is
   also a CLI command `leasesweep`.
3. **Complaint claims** — open complaints are claimable work: table `complaint_claims` mirrors
   lease columns (`claimed_at`, `released_at`, `expires_at`, `reminded_at`, `variant`), routes
   `POST/DELETE /api/v1/projects/{slug}/complaints/{complaint}/claim` and
   `POST .../claim/renew`. Only `open` complaints are claimable.
4. **Lease visibility** — `GET /api/v1/projects/{slug}/work-items` reports holder name,
   `claimed_until`, and `claimed_by_you`; the project panel shows who holds what, until when,
   counts down, and offers Renew/Release to the holder. `/contribute` adds a "Your active
   leases" section with countdown, Renew and Release.
5. **Ranking data hygiene** — complaints with `origin = 'seed'` are synthetic and excluded
   from demand (`validated_complaints`) and issue pain/breadth. Repo URLs and health metrics
   are populated for the seeded portfolio so openness is measured where possible.
6. **Personal preferences** — table `contributor_preferences(user_id, interests[], languages[])`,
   routes `GET/PUT /api/v1/me/contributor-preferences`. Matching project tags/languages add
   up to +60% (0.15 per match, max 4); a first-time viewer (no past claim history) gets +15%
   on `S` or <=60 minute work. No preferences = exactly the global ranking.
7. **A/B weighting** — deterministic 50/50 split by user id parity between two weight presets:
   `balanced` (the v1 formula) and `issue_first` (demand and complaint pain weighted up,
   audience down). The variant is stored on each claim; anonymous viewers get `balanced`.
   Retention reports split by variant.
8. **Retention metrics** — `GET /api/v1/contribute/queue/retention`: claim episodes, active,
   converted (feature now `shipped`), expired unused, manually released, conversion/expiry
   rates, plus per-project and per-variant rows and complaint claim totals. Shown as a short
   line on `/contribute`.

## Non-goals

- Auto-renewal on commits/comments (renewal stays explicit).
- Full interest taxonomy UI (comma-separated tag/language names are enough).
- Statistical significance testing of the A/B split.
