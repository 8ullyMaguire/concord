# Contributor Queue Implementation Plan

> **For Hermes:** implement task-by-task; verify each with cargo tests.

**Goal:** give a first-time contributor a ranked, pickable list of claimable issues
where picks are leases that expire and reappear, ranked by usefulness to more people.

**Architecture:** add `expires_at` to `work_item_claims`; a pure ranking function in a
new `concord_db::contributor_queue` module; API read/write routes on top; `/contribute`
SSR uses the same queue.

**Tech Stack:** Rust (axum, sqlx/PostgreSQL), server-rendered HTML + vanilla JS.

---

### Task 1: Migration for leases

**Files:**
- Create: `crates/db/sql/0005_work_item_leases.sql`
- Modify: `crates/db/src/migrate.rs` (register version 5)

**Step 1:** add SQL from spec §3.
**Step 2:** register migration `version: 5, name: "work_item_leases"`.
**Step 3:** run `scripts/gate.sh` later to prove migration applies on scratch DB.

### Task 2: Lease-aware work items and claims

**Files:**
- Modify: `crates/db/src/feature_work.rs`
- Modify: `crates/db/src/feed_reads.rs` (WorkItem carries `claimed_until`)

**Step 1:** add `LEASE_DAYS: i64 = 14` and `expire_leases(pool)` releasing live claims
whose `expires_at <= now()`.
**Step 2:** `claim()`: expire first; if caller already holds the live claim, renew
`expires_at` and return Ok; if held by another, Held; else insert with `expires_at`.
**Step 3:** add `renew_claim()`, call `expire_leases` in `release_claim`.
**Step 4:** live-claim subqueries use `released_at is null and expires_at > now()`;
`WorkItem` gains `claimed_until`, queries select `expires_at`.

### Task 3: People-first queue ranking

**Files:**
- Create: `crates/db/src/contributor_queue.rs`
- Modify: `crates/db/src/lib.rs` (pub mod)
- Test: unit tests in the new module

**Step 1:** pure structs `Candidate` + `score` function implementing spec §2.3
(project relevance, issue relevance, effort divisor) and `rank(candidates, limit,
max_per_project)`.
**Step 2:** unit tests: validated complaint demand lifts an issue; more audience lifts a
project; unmeasured health is neutral; cap per project holds; ties stable.
**Step 3:** `queue(pool, viewer_id, limit)` SQL: expire leases; select ready/in_progress
features in public non-archived projects with project metrics/member counts/validated
complaint counts, feature complaint pain/linked count, excluding live claims
(by anyone), flagging previously_claimed for viewer history; call `rank`.

### Task 4: API routes

**Files:**
- Modify: `crates/app/src/api/contributions.rs`
- Modify: `crates/app/src/api/feature_work.rs`
- Modify: `crates/app/src/policy.rs`

**Step 1:** `GET /api/v1/contribute/queue` handler (optional bearer via `bearer_user`),
returns `{items, count, pool, limit}`.
**Step 2:** add `POST .../claim/renew`; claim response includes `claimed_until`.
**Step 3:** policy rows for the two new routes (Option A: `queue` Optional false,
`renew` Session true); route lists updated if policy tests demand.

### Task 5: `/contribute` page

**Files:**
- Modify: `crates/web/src/misc.rs`
- Create: `crates/web/assets/js/contribute-queue.js`
- Test: `tests/unit/test_page_review_contribute.py` updated to the queue contract

**Step 1:** handler reads `nav_user`, calls `contributor_queue::queue` with viewer id,
renders ranked cards with project link, why text, lease note, `previously_claimed`
flag, and claim button/sign-in link.
**Step 2:** JS wires claim button to existing POST claim; removes card on success;
handles 409/401/403; no script for signed-out claim absence? always load on page.
**Step 3:** preserve page head/group expectation? update test to assert queue markup.

### Task 6: Verification

- `cargo test -p concord-db --lib` (ranking unit tests)
- `cargo test -p concord-finder --lib`
- `cargo test -p concord-app --lib`, `cargo test -p concord-web --lib`
- frontend `node --check crates/web/assets/js/contribute-queue.js`
- `scripts/gate.sh` with `~/.config/concord/.env` if feasible
- commit, push, then deploy if gate is green.
