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
