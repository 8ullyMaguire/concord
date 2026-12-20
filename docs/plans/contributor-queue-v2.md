# Contributor Queue v2 Implementation Plan

1. Migration `0006_contributor_queue_v2.sql`: `projects.claim_lease_days`,
   `work_item_claims.reminded_at/variant`, `complaint_claims`,
   `contributor_preferences`; register version 6 in `migrate.rs`.
2. `feature_work.rs`: project lease lookup, upsert-safe re-claim, variant on claims,
   `sweep_leases` (expire + reminder notifications), work item holder name.
   New `complaint_work.rs` for complaint claim/renew/release.
3. `contributor_queue.rs`: preferences CRUD, variant presets, personal boost,
   complaints in queue, seed-origin exclusion, active leases, retention report.
4. API: `/contribute/queue/retention`, `/me/contributor-preferences`,
   `/projects/{slug}/lease-days`, complaint claim routes, viewer-aware work-items.
   Policy rows for every new route.
5. Web: `/contribute` preferences, active leases, retention line, kind-aware claim buttons,
   countdowns; project panel holder name/expiry/renew/release; JS updates.
6. Unit + store tests; scratch DB migration + API smoke.
7. Production ops: mark seeded complaints `origin='seed'`; backfill `repo_url` for the 52
   seeded projects; run `healthsync --fetch`; promote starter batch (phase top issues +
   seeded ideas) to `ready`; verify contributors queue shows them.
8. `make openapi`, background `make gate`, deploy, live verify, e2e coverage, vault note.
