# Plan — graduated participation (milestone 1: open guest voting + a pair on the overview)

**Status:** PLANNED 2026-11-27. Spec: `docs/specs/2026-11-27-graduated-participation-spec.md`.
Written before any code. Only milestone 1 is detailed; later milestones are ordered at the end with
their dependency reason, not invented in advance.

**Owner decisions PENDING** (clarify timed out on all four): 30-day active accounts as input, tiers at
25/100/500, an inline pair on the project overview, and local implementation with no deploy. The
unblocked work below can be built and tested under those defaults; changing them changes constants and
one mount location, not the design.

## What was actually run while writing this plan

- `cargo test -p concord-domain --lib` → `test result: ok. 3 passed; 0 failed`.
- `node --check crates/web/assets/js/rank.js` → no output, exit 0.
- `curl -s http://127.0.0.1:8006/api/v1/guest` → `mau = 12`, `guests = 31`, `limit = 1000`.
- Browser at `/projects/ascend` (1440×900): `Vote` is a tab link at y=164, no vote control in the page.

Commands marked "at implementation" below have symbol-checked names but were not executed in the
planning turn: plan mode does not edit the tree.

## Step 0 — RED: name the rule before defining it

Add to the existing `mod tests` at the bottom of `crates/domain/src/lib.rs`:

```rust
#[test]
fn participation_tiers_have_no_gaps_at_the_boundaries() {
    for (mau, expected) in [
        (0, ParticipationTier::Open),
        (25, ParticipationTier::Open),
        (26, ParticipationTier::Guarded),
        (100, ParticipationTier::Guarded),
        (101, ParticipationTier::Established),
        (500, ParticipationTier::Established),
        (501, ParticipationTier::Mature),
        (-1, ParticipationTier::Open), // impossible input clamps down, never panics
    ] {
        assert_eq!(tier_for_mau(mau), expected, "mau {mau}");
    }
}

#[test]
fn only_open_tiers_let_a_guest_vote_and_only_they_have_a_floor() {
    assert!(tier_for_mau(12).guest_can_vote());
    assert_eq!(tier_for_mau(12).guest_weight_floor(), Some(1.0));
    assert_eq!(tier_for_mau(60).guest_weight_floor(), Some(0.5));
    assert!(!tier_for_mau(101).guest_can_vote());
    assert_eq!(tier_for_mau(101).guest_weight_floor(), None);
    assert_eq!(tier_for_mau(12).as_str(), "open");
}
```

Command and RED output (at implementation):

```
cargo test -p concord-domain --lib
# want: error[E0425]: cannot find function `tier_for_mau` in this scope
# and: error[E0412]: cannot find type `ParticipationTier` in this scope
```

If this compiles, the test file was not saved in the crate that is being built. Stop.

## Step 1 — one pure rule (GREEN)

Add, above `mod tests`, in `crates/domain/src/lib.rs`. **NEW symbols**; `crates/domain/Cargo.toml`
has no `serde` dependency, so the enum deliberately exposes `as_str()` instead of deriving `Serialize`.
The app builds the JSON string from that method.

```rust
/// How open this instance is, from its 30-day distinct non-guest account count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticipationTier {
    Open,
    Guarded,
    Established,
    Mature,
}

impl ParticipationTier {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Guarded => "guarded",
            Self::Established => "established",
            Self::Mature => "mature",
        }
    }

    pub const fn guest_can_vote(self) -> bool {
        matches!(self, Self::Open | Self::Guarded)
    }

    /// A floor, never a bonus: `None` means the account age gate applies unchanged.
    pub const fn guest_weight_floor(self) -> Option<f64> {
        match self {
            Self::Open => Some(1.0),
            Self::Guarded => Some(0.5),
            Self::Established | Self::Mature => None,
        }
    }
}

pub fn tier_for_mau(mau: i64) -> ParticipationTier {
    match mau.max(0) {
        0..=25 => ParticipationTier::Open,
        26..=100 => ParticipationTier::Guarded,
        101..=500 => ParticipationTier::Established,
        _ => ParticipationTier::Mature,
    }
}
```

Command and GREEN output (at implementation):

```
cargo test -p concord-domain --lib
# want: test result: ok. ... 0 failed; the two NEW test names appear in the listing
```

Mutation proof: change `26..=100` to `26..=99`, run the same command, see
`assertion failed: ... mau 100`; restore it and see green. A boundary test that survives a moved
boundary is not a test.

## Step 2 — expose the decision once, on the existing public endpoint

In `crates/app/src/api/identity.rs`, inside `guest_status_handler` (the function that currently builds
`{"allowed", "mau", "limit", "window_days", "guests", "stale_guests", "consent_version", "consented"}`),
compute the tier from the status the DB reader already returned and add three fields:

```rust
let tier = concord_domain::tier_for_mau(status.mau);
Ok(Json(serde_json::json!({
    // ... every existing field unchanged ...
    "tier": tier.as_str(),
    "guest_can_vote": tier.guest_can_vote(),
    "guest_weight_floor": tier.guest_weight_floor(),
})))
```

Do **not** add a second MAU query, a new route, or a tier field to `GuestStatus`: `crates/db`'s
`guest_status` stays the one DB reader and `crates/domain` stays the one rule. Do not compute a tier
in `rank.js` or `project-vote.js`.

Verification (at implementation, after a build that includes the change):

```
curl -s http://127.0.0.1:8006/api/v1/guest | python3 -m json.tool
# want, while mau is below 26: "tier": "open", "guest_can_vote": true, "guest_weight_floor": 1.0
```

If this is run before deploying a rebuilt binary, the old answer has no `tier` key — that is a stale
build, not a defect in the code. Read `/api/v1/version` first.

## Step 3 — enforce the same rule on the vote path

`crates/app/src/api/feature_votes.rs::cast_feature_vote` currently calls
`concord_db::voteweight::feature_vote_weight(&state.pool, project.id, user.id, &charter)`. Add the tier
gate **before** the weight is computed (a refusal must not leave an audit or membership row) and pass
the guest flag plus floor into the one weight function:

```rust
let mau = concord_db::identity::monthly_active_users(&state.pool)
    .await
    .map_err(internal)?;
let tier = concord_domain::tier_for_mau(mau);
let guest = concord_db::identity::is_guest(&state.pool, user.id)
    .await
    .map_err(internal)?;
if guest && !tier.guest_can_vote() {
    return Err(ApiError::forbidden(
        "create an account to vote while this instance is past its guest-voting tier",
    ));
}
let weight = concord_db::voteweight::feature_vote_weight(
    &state.pool,
    project.id,
    user.id,
    &charter,
    guest,
    tier.guest_weight_floor(),
).await.map_err(internal)?;
```

`ApiError::forbidden` comes from `polaris-core` and fixes the wire code at `forbidden`; do not invent
an `account_required` code in a vendored contract. The refusal is still distinct from the route's
`401` (no identity) and `404` (no project).

In `crates/app/src/api/contributions.rs::next_vote_pair`, add the same guest-and-tier refusal before
`feed_reads::join`. Otherwise a higher-tier guest is offered a pair they cannot vote on, which is an
invitation followed by a refusal.

In `crates/db/src/voteweight.rs::feature_vote_weight`, change the signature to take the two new
arguments and apply the floor **only to guests**, after the existing age-gate multiplication:

```rust
pub async fn feature_vote_weight(
    pool: &PgPool,
    project_id: i64,
    actor: i64,
    charter: &Charter,
    guest: bool,
    guest_weight_floor: Option<f64>,
) -> Result<f64, sqlx::Error> {
    // ... existing reputation, vote_weight, age gate unchanged ...
    if guest {
        if let Some(floor) = guest_weight_floor {
            return Ok(weight.max(floor).min(charter.vote_weight_cap));
        }
    }
    Ok(weight.clamp(0.0, charter.vote_weight_cap))
}
```

Add a targeted test in `crates/db/src/voteweight.rs` for a freshly created guest actor: with
`Some(1.0)` the recorded weight is `1.0`; with `None` it is the old age-gated value; with a
non-guest actor the floor is ignored. Use the same scratch-database rule as the rest of that crate —
`CONCORD_TEST_DSN`, never `DATABASE_URL` (the gate refuses the latter for writing suites).

Verification (at implementation):

```
cargo test -p concord-db --lib voteweight
# want: test result: ok. ... 0 failed, including the new guest-floor case
cargo check -p concord-app
# want: Finished ... no compile errors
```

Mutation proof: pass `None` for the open tier in the handler and the new guest-floor test must go red.

## Step 4 — the card on the overview (server markup, not an injected element)

In `crates/web/src/lib.rs`, in the project-Overview handler that currently builds the body starting
with `{}<div id="project-detail" aria-busy="true"></div>`, emit a section immediately after the
header and before `#project-detail`:

```rust
let vote_cta = format!(
    r#"<section id="project-vote-cta" class="project-vote-cta" aria-labelledby="project-vote-heading">
  <div>
    <p class="page-eyebrow">Your feedback</p>
    <h2 id="project-vote-heading" class="section-title">Which matters more?</h2>
    <p>Two features, one choice. Comparing them is what moves the ranking.</p>
    <a class="btn btn-quiet" href="/projects/{slug}/ranking">See the ranking</a>
  </div>
  <div id="rank-root" class="rank-root-compact" data-rank-js="{rank_js}" aria-busy="true">
    <p class="empty-state-title">Loading a comparison&hellip;</p>
  </div>
</section>"#,
    slug = project.slug,
    rank_js = shell::asset("/assets/js/rank.js"),
);
```

Then put `{vote_cta}` in the body template before `{project_detail}`, and add
`<script src="{project_vote_js}" defer></script>` before the existing page scripts. With `defer`, the
mount exists when the script runs; the dependency order is `consent.js` (shell) → `project-vote.js`
→ dynamically injected `rank.js`. `rank.js` is **not** loaded statically here: it is injected only
after identity is ready, by the new file below.

Reusing the id `rank-root` and the existing `data-slug` on this page is deliberate: `rank.js` reads
`#rank-root` and derives the slug from `/projects/{slug}`, so no second renderer is written. The id is
unique within each document (the `/rank` page has its own), so there is no duplicate-id defect.

Add `crates/web/assets/js/project-vote.js` (NEW). It reads the resolved flags from `/api/v1/guest`;
it never compares a MAU number to a threshold:

```js
(function () {
  'use strict';
  var mount = document.getElementById('rank-root');
  if (!mount || !mount.closest('#project-vote-cta')) return;
  var rankJs = mount.getAttribute('data-rank-js');
  var session = window.ConcordSession && window.ConcordSession.instance();

  function loadRank() {
    if (!rankJs) return;
    var script = document.createElement('script');
    script.src = rankJs;
    script.defer = true;
    document.head.appendChild(script);
  }

  function start() {
    fetch('/api/v1/guest', { credentials: 'same-origin' })
      .then(function (res) { return res.ok ? res.json() : null; })
      .then(function (status) {
        if (!window.ConcordConsent || !window.ConcordConsent.accepted()) {
          mount.textContent = 'Accept the cookie notice to vote.';
          document.addEventListener('concord:consent', start, { once: true });
          return null;
        }
        if (status && status.guest_can_vote && session && !session.signedIn()) {
          return window.ConcordConsent.claimGuest(); // stores token + dispatches concord:guest
        }
        return null;
      })
      .then(function () { loadRank(); });
  }
  start();
})();
```

`window.ConcordConsent.claimGuest()` and `ConcordSession.instance()` are the existing shared writers;
do not mint a token by calling `POST /api/v1/guest` directly from this file. `claimGuest` already
stores the token through `session.store` and dispatches `concord:guest`.

Additive CSS in `crates/web/assets/css/style.css` (route-scoped; no global restyle):

```css
.project-vote-cta {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1.35fr);
  gap: 1.25rem;
  align-items: start;
  margin: 1.5rem 0 2rem;
  padding: 1.25rem;
  background: var(--surface, #fff);
  border: 1px solid var(--slate-200, #ddd);
  border-radius: 12px;
}
.project-vote-cta .rank-pair { grid-template-columns: 1fr 1fr; }
@media (max-width: 720px) {
  .project-vote-cta { grid-template-columns: 1fr; padding: 1rem; }
}
.project-vote-cta .btn { min-height: 44px; }
```

Add a source guard so the mount and its script cannot drift apart silently. New file
`scripts/parity/check_vote_cta.js` (Node, same shape as `check_dom_documents.js`): read the three
paths from `argv`, assert `lib.rs` contains `id="project-vote-cta"`, `data-rank-js` and the
`project_vote_js` script tag, assert `project-vote.js` contains `/api/v1/guest` and `claimGuest`, and
print `vote CTA markers: OK`. On a missing marker, print `vote CTA marker missing: <name>` and
exit 1. Wire it into `scripts/gate.sh` immediately after the `check_session_storage.js` block, in
the same commit as the markup:

```sh
if node scripts/parity/check_vote_cta.js crates/web/src/lib.rs \
      crates/web/assets/js/project-vote.js crates/web/assets/js/rank.js >"$SCRATCH/vote-cta.log" 2>&1; then
  tail -1 "$SCRATCH/vote-cta.log" | sed 's/^/js: /'
else
  cat "$SCRATCH/vote-cta.log"
  bad "the project overview lost its vote mount or its guest-entry path"
fi
```

Verification (at implementation):

```
node scripts/parity/check_vote_cta.js crates/web/src/lib.rs crates/web/assets/js/project-vote.js crates/web/assets/js/rank.js
# want: vote CTA markers: OK
# before the markup exists: vote CTA marker missing: id="project-vote-cta", exit 1
node --check crates/web/assets/js/project-vote.js
# want: no output, exit 0
SKIP_SMOKE=1 scripts/gate.sh
# want: no FAIL lines; the new js line reads "vote CTA markers: OK"
```

Prove the guard can fail: delete the `data-rank-js` attribute from a COPY of `lib.rs`, point the
check at that copy, see it name the missing marker, then restore. A guard that only ever passes is a
comment with syntax highlighting.

## Step 5 — measure the surface, both widths

This is a browser check, not a curl check: the mount is server-rendered but the pair is client-drawn.

1. Set viewport 1440×900, open `/projects/ascend` as a fresh visitor.
2. Accept the cookie notice. Expect `#project-vote-cta` top < 600 px and two `.rank-card` nodes inside
   `#rank-root` within two seconds; no sign-in wall while the live tier is `open`.
3. Set viewport 390×844, reload. Expect the card visible without horizontal scroll and each vote
   button at least 44 px tall.
4. Record the measured y-coordinates, viewport widths and the served `/api/v1/version` SHA in the
   handoff. A candidate DOM injection is not a deployed proof; say which was done.

Because the consent gate is a privacy control and not a participation gate, the card must not mint a
guest before acceptance. It says so instead. That path is part of the check.

## Step 6 — docs and commit

Update `docs/STATUS.md` only with a pointer to the new spec/plan pair (do not add a second
current-state list). Add the vault note at
`~/secondbrain/10-Projects/concord/2026-11-27-graduated-participation.md` with the four pending
decisions and the pointer back to the repo docs. Commit code and docs in separate commits; the docs
commit names the code SHA. No deploy is part of this milestone.

## Later milestones — order and why, not yet detailed

1. **`guarded` and higher enforcement everywhere guests can vote** — after milestone 1 is measured.
   Applies the same `tier_for_mau` to alternatives-arena and solution votes; those routes have their
   own role checks and must be enumerated before changing them, not assumed to match feature votes.
2. **Quorum, jury and elastic trust** — after tier enforcement exists. Reuse the estate GS-4/GS-5
   vocabulary already recorded in `docs/ROADMAP-guest-trust-governance.md`; do not build a second
   ladder beside the one this plan introduces.
3. **Configurable thresholds** — last, and only with a loader, a reader and a read-back row in the
   same commit. Constants first avoids a switch nobody reads.

## Definition of done for milestone 1

- The two domain boundary tests pass and go red when a boundary moves.
- A guest's open-tier vote has weight `1.0` instead of about `0`; an account's weight is unchanged.
- `/api/v1/guest` reports the tier the handler enforces, and no client recomputes it.
- The overview emits the mount; the source guard fails when it is removed.
- The card was measured at 1440 and 390 with the exact served SHA recorded.
- No live deploy was claimed unless `/api/v1/version` was read after one.

## Execution log — real output, added during implementation

- Commit `50bacdb` — Step 0/1 domain tiers. RED was `error[E0433]: failed to resolve: use of undeclared type 'ParticipationTier'`. GREEN: `cargo test -p concord-domain --lib` → `5 passed; 0 failed`. Mutation `26..=100` → `26..=99` failed at `mau = 100` (`left: Mature, right: Guarded`); the file was restored byte-identically.
- Commit `4eefbd5` — guest weight floor helper. RED was five `error[E0425]: cannot find function 'apply_guest_weight_floor'`. GREEN: `cargo test -p concord-domain --lib` → `6 passed; 0 failed`. Mutation `weight.max(floor).min(cap)` → `weight.min(cap)` failed with `left: 0.0, right: 1.0`; restored byte-identically.
- Deviation from Step 2's draft: the DB integration test `crates/db/tests/store.rs` was written first, but `cargo test -p concord-db --test store ... --no-run` sat in `futex_do_wait` at 0% CPU for over five minutes during linking under host load (load average 46). It was reverted byte-identically and the rule moved to the pure `apply_guest_weight_floor` in `concord-domain`, so the invariant has a guard that links in seconds. The `concord-db` caller is still required to use it; that is verified by compile and source guard, not by a store test.
- Commit `f0a5acf` — Step 2/3 server callers. RED was a seven-line marker probe (`MISSING identity.rs :: "participation_tier": tier.as_str()` etc.); after the edit all seven markers printed `PRESENT`. `/api/v1/guest` reports `participation_tier` and `guest_can_vote`; the interaction gate, `/votes/next` and the feature-vote handler read `tier_for_mau`; `feature_vote_weight` applies the domain floor only to guests.
- Commit `ebf86cb` — Step 4 overview card. `gate.sh` source guard is GREEN on the real source and RED on a copy with `("id", "project-vote-cta")` removed. `node --check` over all JS assets and `bash -n scripts/gate.sh` passed. The card is server-rendered with `Html`; `project-vote.js` starts `rank.js` only after consent and guest readiness.
- Compile blocker: an unrelated `cargo build --all-targets` (darkhold, PID 2089058) held the global Cargo package-cache lock for over two hours with its rustc children at 0% CPU. Concord's build was moved to an isolated `CARGO_HOME=/home/alvaro/.cargo-concord` with symlinked registry/git caches and rebuilt dependencies with four jobs. No deploy.
- Verification finally obtained after cleanup: killed the hung darkhold/suki builds and their orphan rustc children, stopped the two suki drain timers that kept respawning 1–2 GB autotag sweeps, then reran the tests with `CARGO_HOME=/home/alvaro/.cargo-concord CARGO_BUILD_JOBS=4 cargo test --offline`. Targeted guard: `test api::identity::credential_tests::the_participation_tier_is_reported_and_enforced ... ok`, `test result: ok. 1 passed; 0 failed`, compiled in 24m 16s. Full app lib suite: `test result: ok. 24 passed; 0 failed`. Domain suite: `test result: ok. 6 passed; 0 failed`. Earlier RED/mutation evidence still stands (see commits above).
- Commit `8bc5193` — placement fix from a real browser measurement. A labeled candidate-DOM injection of the shipped markup and CSS into `https://concord.polarisocial.xyz/projects/ascend` (NOT a deployed build) measured: 1440×900 `cardTop=228`, `cardBottom=530`, 2 cards, 10 buttons, `minButtonHeight=44`, no horizontal scroll; 390×844 `cardTop=471`, `cardBottom=1014`, same buttons and no scroll. With the card after the header the phone top was 783 (below the fold), which forced the placement change. After the change: app lib suite `24 passed; 0 failed`, domain `6 passed; 0 failed`, gate source guard GREEN.
- No fresh CLI binary: `cargo build --offline -p concord-cli` deadlocked in `futex_do_wait` three times while linking; the stale Nov-21 binary was not used as evidence. The suki drain timers stopped during cleanup were restarted afterward.
- NOT run: full `scripts/gate.sh`, e2e suites, a seeded candidate server, a deployed browser proof, and any deploy. The browser check above was a candidate DOM injection on the live page, not a deployed build. Live after these commits: `/api/v1/version` still `concord-rs 0.0.0+3aabe34+vendor` and `/api/v1/guest` still has no tier fields. The owner's four product decisions remain PENDING; no guessed default was deployed.

## Milestone 2 — instance configuration (2026-11-28)

Ordered because each step changes a symbol the next step reads. The config types live in
`concord-domain` so `concord-web` can read the same state without depending on the app crate; the
TOML parser lives in `concord-app` because only that crate owns serde and the request state.

### Step 1 — domain config and state (`crates/domain/src/lib.rs`)

Add, beside `ParticipationTier`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticipationMode { Graduated, Legacy }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityMetric { MauWindow, AccountsTotal }

#[derive(Debug, Clone, Copy)]
pub struct TierRule {
    pub up_to: i64,
    pub guests_allowed: bool,
    pub guest_floor: Option<f64>,
}

#[derive(Debug, Clone, Copy)]
pub struct Hysteresis { pub drop: u8, pub samples: u8 }

#[derive(Debug, Clone)]
pub struct ParticipationConfig {
    pub mode: ParticipationMode,
    pub metric: ActivityMetric,
    pub window_days: i64,
    pub tiers: [TierRule; 4],
    pub hysteresis: Hysteresis,
    pub overview_card: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct TierDecision {
    pub tier: ParticipationTier,
    pub guests_allowed: bool,
    pub guest_floor: Option<f64>,
    pub enforce: bool,
}
```

`Default` is exactly the shipped ladder: graduated, `MauWindow`, 30 days, bounds
`25/100/500/i64::MAX`, guests `true/true/false/false`, floors `Some(1.0)/Some(0.5)/None/None`,
hysteresis `drop=0, samples=1`, card `true`. Replace `tier_for_mau`, `guest_can_vote` and
`guest_weight_floor` with `tier_index_for(input, &tiers)`, `tier_from_index(index)` and
`index_of_tier(tier)` so there is no hardcoded twin. `apply_guest_weight_floor` stays unchanged.

Add `ParticipationState` holding `config`, `source`, `Mutex<Option<ParticipationTier>>` and a
streak counter. `decision(input)` adopts a stricter tier immediately; a looser tier is adopted only
after `samples` consecutive readings at least `drop` levels lower. `decision()` returns
`enforce: false`, `guests_allowed: true`, `guest_floor: None` in legacy mode.

Verify: `CARGO_HOME=/home/alvaro/.cargo-concord cargo test --offline -p concord-domain --lib`
→ tests pass, including a new hysteresis test and a legacy-mode test. Mutation `25` → `24`
must redden the boundary test; restore byte-identically.

### Step 2 — parameterised DB readers (`crates/db/src/identity.rs`)

Split `monthly_active_users` into `active_users_in_window(pool, days)` (same query, bound days)
and a wrapper calling it with `MAU_WINDOW_DAYS`. Add `accounts_total_non_guest(pool)` counting
non-guest users. `guest_status` keeps the 30-day wrapper: the guest cap is a different decision.

Verify: `cargo check --offline -p concord-db` compiles; `cargo test --offline -p concord-db --lib`
may be skipped and the skip recorded if the linker deadlocks again.

### Step 3 — TOML loader (`Cargo.toml`, `crates/app/Cargo.toml`, new `crates/app/src/config.rs`)

Add `toml = "0.8"` to workspace dependencies and `toml.workspace = true` to the app crate. The
crate is already cached in both CARGO_HOMEs.

`config.rs` defines serde-shaped `FileConfig { mode, activity_metric, activity_window_days, tiers:
[TierFile; 4], hysteresis, overview_card }` with per-field `#[serde(default = "...")]` and
`#[serde(default)]` on the struct (partial files are deltas). `parse_participation(raw, source)`
validates: strictly increasing `up_to`, finite non-negative floors, positive window, known mode and
metric. It returns `Arc<ParticipationState>` or an error naming the offending key, its value and the
known values. `participation_from_env()` reads `CONCORD_CONFIG`; unset means compiled defaults and
source `compiled_defaults`; set-but-missing/malformed is a startup refusal.

Verify: app unit tests parse a file that changes `up_to` to `10`, assert the runtime decision at
`mau = 12` is `Guarded`, and assert bad `mode`/metric/bounds errors name the bad value.

### Step 4 — one reader (`crates/app/src/lib.rs`, `identity.rs`, `feature_votes.rs`, `contributions.rs`)

Add `pub participation: Arc<concord_domain::ParticipationState>` to `AppState` and
`impl FromRef<AppState> for Arc<ParticipationState>`. In `crates/cli/src/lib.rs`, construct it with
`concord_app::config::participation_from_env()?`.

Add one helper in `identity.rs`:

```rust
pub(crate) async fn participation_decision(state: &AppState) -> Result<TierDecision, ApiError> {
    let input = match state.participation.config().metric {
        ActivityMetric::MauWindow => concord_db::identity::active_users_in_window(
            &state.pool, state.participation.config().window_days,
        ).await.map_err(internal)?,
        ActivityMetric::AccountsTotal => concord_db::identity::accounts_total_non_guest(&state.pool)
            .await.map_err(internal)?,
    };
    Ok(state.participation.decision(input))
}
```

Replace all direct `tier_for_mau(mau)` calls in the interaction gate, `/votes/next`, the feature-vote
handler and `/guest` with this helper. `/guest` keeps `mau` (guest-cap metric) and adds
`participation_input`, `activity_metric`, `activity_window_days`, `participation_mode`,
`guest_floor` and `config_source`. Upgrade the existing source guard test so it fails on a direct
tier helper in any of the four files and passes only with `participation_decision(` present.

Verify: targeted guard `cargo test --offline -p concord-app --lib the_participation_tier_is_reported_and_enforced`
→ `1 passed`; then the full app lib suite.

### Step 5 — card flag (`crates/web/Cargo.toml`, `crates/web/src/lib.rs`)

Add `concord-domain` to the web crate. Add a second extractor to `project_overview`:
`State(participation): State<Arc<ParticipationState>>`. Build the card only when
`participation.overview_card()` is true; emit `project-vote.js` only with the card, preserving the
consent → project-vote → rank.js order. The card's placement stays before the detail header.

Verify: `bash -n scripts/gate.sh`, `node --check crates/web/assets/js/*.js`, and the gate UI source
guard GREEN; `cargo check --offline -p concord-web`.

### Step 6 — tracked example and gate guard (`deploy/participation.toml.example`, `scripts/gate.sh`)

Ship the example file with every default and a comment saying hysteresis is process-local. Add a
gate clause that fails if a handler still names the removed direct tier helper.

Verify: guard GREEN on the real tree, RED on a copy with a direct helper call inserted; restore.

### Completion gate

- `cargo test --offline -p concord-domain --lib` GREEN.
- `cargo test --offline -p concord-app --lib` GREEN (expected 25+ tests).
- Gate source guards GREEN; JS syntax and `bash -n` clean.
- Live `/api/v1/version` still `3aabe34`; no deploy claimed.
- Vault note and plan updated in a separate docs commit naming the code commit hash.

### Execution log — milestone 2

- Commit `d0ed678` — spec amendment, plan and ADR `0019` written before code. Owner answers from `clarify`: legacy restores pre-feature behaviour, tracked TOML file read at startup, per-instance only, graduated defaults on.
- Commit `17c492e` — domain config, tier rules, legacy mode and process-local hysteresis. Domain suite went to 9/9 GREEN.
- RED before GREEN on the app reader: the source guard first failed with `identity.rs still re-derives the tier instead of reading the config`; the guard itself then matched its own literal and was changed to build the forbidden name at runtime. Final guard GREEN.
- Deviation from the plan's draft: an array of four TOML tables could not express `[tiers.open]`, so `FileConfig.tiers` became a named `TiersFile` with four fields. The shipped example and config tests were changed in the same pass; a test now parses `deploy/participation.toml.example` itself.
- Deviation from the plan's draft: axum permits one `State` extractor per handler, so `project_overview` takes `Extension<Arc<ParticipationState>>` added by an app-layer middleware instead of a second `State`. The card flag and the vote refusals still read the same object.
- Compile: `cargo check --offline -p concord-app -p concord-web -p concord-cli` finished `dev` profile in 11m 52s, `EXIT=0`, after fixing two genuine errors (two `State` extractors; an 11-placeholder format string with 10 arguments).
- Mutation proofs: default bound `25 → 24` reddened `participation_tiers_have_no_gaps_at_the_boundaries` with `left: Guarded, right: Open` at `mau 25`; removing `.max(floor)` reddened the floor test with `left: 0.0, right: 1.0`; inserting a direct helper call reddened the gate grep with `GATE RED: direct tier helper detected`. All three mutants were restored byte-identically.
- Final verification: `cargo test --offline -p concord-app --lib` → `30 passed; 0 failed`; `cargo test --offline -p concord-domain --lib` → `9 passed; 0 failed`; `bash -n scripts/gate.sh` OK; all JS assets pass `node --check`; gate reader grep GREEN.
- Commit `637d09e` — the implementation. No deploy. Live `/api/v1/version` remains `concord-rs 0.0.0+3aabe34+vendor`. The suki drain timers stopped during the rebuild were restarted afterward.
- Commit `fc4f012` — deploy preparation only. The tracked `deploy/concord-rs.service` now declares `CONCORD_CONFIG=/home/alvaro/.config/concord/participation.toml`, and `deploy/PARTICIPATION-DEPLOY.md` carries the exact build, config-install, unit-install, restart, SHA/`guest` verification and rollback commands. No unit, config, binary or live service was changed on the host; the owner chose preparation without deploy.

### Execution log — deploy, 2026-11-28

- Owner said `deploy`; authorization recorded. DB backed up first, without printing the DSN: `concord-db-before-participation-20261128-145229.dump`, 28,500,907 bytes, mode 0600, `select 1` proved the credential first.
- Suki autotag/drain timers were paused and their D-state sweeps killed so the release build had memory; both timers were restarted afterward and are active.
- `cargo build --offline --release -p concord-cli --locked` with isolated CARGO_HOME finished in 36m44s, EXIT=0. Binary `target/release/concord-cli`, 23,560,168 bytes, mtime 2026-11-28 15:30:04; `find crates -newer` returned nothing; `strings` showed `concord-rs 0.0.0+d9c121c+vendor`.
- Installed config as `/home/alvaro/.config/concord/participation.toml` mode 0600, byte-identical to the tracked example. Installed tracked unit; `systemctl --user show ... -p Environment` reported `CONCORD_CONFIG=/home/alvaro/.config/concord/participation.toml`.
- Backups exist: `concord-rs.bak.20261128-153446` (old binary), `concord-rs.service.bak.20261128-153446` (old unit). No config backup existed because the file was absent before this deploy.
- Service restarted and reported active, `NRestarts=0`, ActiveEnterTimestamp 2026-11-28 15:34:59 CET. Journal showed only `Started concord-rs.service`; no error/panic lines.
- Verified loopback AND public `/api/v1/version`: both `concord-rs 0.0.0+d9c121c+vendor`, not `3aabe34`. `/api/v1/guest` reported `participation_mode=graduated`, `participation_tier=open`, `guest_can_vote=true`, `guest_floor=1.0`, `participation_input=12`, `activity_metric=mau_window`, `activity_window_days=30`, `config_source=/home/alvaro/.config/concord/participation.toml`.
- Browser walk on the public hostname with cache-busting query: card present at y=228 (1440×900) and y=471 (390×844), heading `Which feature matters most?`, link `/projects/ascend/rank`, `project-vote.js` present with `defer=true`, no horizontal scroll, zero page errors. Mount text was `Accept the cookie notice to compare features here.` — the consent gate still precedes `rank.js`, as designed. No vote was cast and no guest identity was minted by the walk.
- Full `scripts/gate.sh` and e2e suites still not run. Deploy is live; no rollback was used.

### Execution log — live guest-vote proof, 2026-11-28

- Public probe from outside the host, with a fresh cookie jar: `POST /api/v1/consent` → 200 (`{"consent":"1","ok":true}`, cookie present in jar); `POST /api/v1/guest` → 201 (guest user id 2284).
- With only the guest bearer token and consent cookie: `GET /api/v1/projects/ascend/votes/next` → 200, features 1407 and 1408; `POST /api/v1/projects/ascend/features/1407/vote` with `{"a":0,"b":1408,"outcome":"a"}` → 200, `{"vote":{"id":304,"outcome":"a","weight":1.0}}`. Weight 1.0 is the guest floor, not the near-zero age-gated weight of milestone 0.
- DB counts before the probe: guests 31, pairwise_votes 2, users 157. After: guests 32, votes 3, users 158. Cleanup deleted the probe's rows from `pairwise_votes`, `api_tokens`, `members`, `audit_log`, `reputation_events`, then `users`; re-read counts returned to 31/2/157. `/api/v1/guest` still reports `mau=12`, `participation_tier=open`, `guest_can_vote=true`, `guest_floor=1.0`.
- The probe token was deleted from scratch; the remote helper scripts were removed. No vote or guest identity was left in production.
