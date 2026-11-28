# Spec — graduated participation, and arena voting on the project's front door

**Status:** PROPOSED 2026-11-27. The four product forks were put to the owner with `clarify`; the form
timed out unanswered. The defaults below are a working proposal, not a settled owner decision. They are
marked PENDING in `docs/plans/2026-11-27-graduated-participation.md` and must be confirmed before a
public-behaviour deploy. Milestone 1 is specified for local implementation only.

## One sentence

While few people are active, any visitor who accepts the cookie notice can compare features on a
project's own page; as the 30-day active-account count rises, gates tighten in automatic tiers, and the
comparison is never more than one glance away.

## Why this is worth doing (measured 2026-11-27)

All numbers came from the live Rust service (`concord-rs 0.0.0+3aabe34+vendor`) and the checkout at
`3aabe34`; none is an estimate.

| question | command | measured answer |
|---|---|---|
| how big is the instance? | `curl -s http://127.0.0.1:8006/api/v1/guest` | `mau = 12`, `guests = 31`, `limit = 1000`, `allowed = true`, `window_days = 30` |
| how much voting has there ever been? | `psql "$DSN" -c 'select count(*) from pairwise_votes'` | `2` rows, against `6238` features and `73` arenas |
| how many accounts exist? | `psql "$DSN" -c 'select count(*) from users'` | `157`, of which `31` are guests |
| what is the anonymous voting experience? | browser at `https://concord.polarisocial.xyz/projects/ascend/rank` | `Sign in to rank`, no pair rendered, even after accepting the cookie notice |
| what does the server answer anonymously? | `curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:8006/api/v1/projects/ascend/votes/next` | `401` (`Policy::Session`, `crates/app/src/policy.rs`) |
| where is voting on a project visit? | browser at 1440×900 on `/projects/ascend` | no vote control in the page; `Vote` is a small tab link at y=164 in a 12-link strip, two clicks from the pair |

Two defects follow, and they are independent:

1. **The gate is a cliff, not a ladder.** `crates/db/src/identity.rs::guest_status` allows every guest
   write while `mau < CONCORD_GUEST_MAU_LIMIT` (default `1000`) and refuses every guest write the
   moment it reaches the cap — including writes from guests already inside. There is no intermediate
   state, and nothing else tightens as the instance grows. At `mau = 12` the product still behaves as
   though it were at 999: the `/rank` page's own client refuses anonymous visitors
   (`crates/web/assets/js/rank.js::renderAnonymous`) and its server route answers `401`.
2. **Even a guest who did vote would barely count.** `crates/db/src/voteweight.rs::feature_vote_weight`
   computes `vote_weight(reputation, 1.0, cap)` — `1.0` for a brand-new identity — then multiplies by
   `age_gate_multiplier(account_age_days(...))`, which is `0` at creation and reaches `1` only at
   seven days. A newly minted guest therefore records a vote with weight about `0`. Opening the door
   without a weight floor would collect feedback that cannot move a ranking, which is the one thing
   the owner says matters.

The site has 6238 features and two pairwise votes. That is a reach measurement, not a ranking signal:
the first problem to fix is whether anyone can reach the pair.

## What ships in milestone 1 (the only detailed slice)

- A single pure tier function over the existing 30-day MAU number, exposed through the existing public
  `/api/v1/guest` payload. No new table, no migration, no restart, no hand-edited config value.
- At the `open` tier, a visitor who accepts the cookie notice gets a one-click guest identity and can
  compare features without signing up; their vote carries a real weight floor instead of `0`.
- On the project overview, a comparison card above the fold with the same pair controls the `/rank`
  page uses. The card is a first-class mount in the server-rendered document, not a script that
  searches for an element nobody emits.
- At higher tiers the same one function refuses guest voting with `403 account_required` and the page
  shows a sign-in prompt. No second implementation of the rule in JavaScript.

## The tier ladder (PENDING owner confirmation)

The input is `monthly_active_users(pool)`: distinct non-guest `audit_log` actors in 30 days, already
computed by `crates/db/src/identity.rs`. It is the number the public status endpoint already reports;
using a 7-day window instead would read `1` today and make the ladder unreachable in practice, and
counting all accounts would read `157` and start the instance in a higher tier than its actual
activity supports.

| tier | MAU band | feature-pair voting | vote weight for a guest | guest limit backstop |
|---|---|---|---|---|
| `open` | 0–25 | guest allowed, no sign-up | floor `1.0` | still `1000` |
| `guarded` | 26–100 | guest allowed | floor `0.5` | still `1000` |
| `established` | 101–500 | account required | not applicable | still `1000` |
| `mature` | 501+ | account required; reputation/quorum rules stay in force | not applicable | still `1000` |

The bands are proposed defaults, not measurements of a natural break in the data; they are deliberately
below the existing 1000-account cliff so the ladder does something before the cliff is reached. The
guest cap remains as a backstop in every tier; this change does not remove or raise it.

Capabilities **not** changed by milestone 1: creating projects, features or complaints; taxonomy and
list votes; alternatives arenas; consensus quorum and jury rules; the cookie-consent gate. Those keep
their current rules and are listed as later milestones in the plan. This is deliberate: a first slice
that opens every write at once cannot be attributed to any one gate.

## Invariants

1. **One rule.** `tier_for_mau(mau)` in `crates/domain/src/lib.rs` is the only place that maps a count to
   a tier and its permissions. The handlers call it with the MAU that the one existing DB reader,
   `guest_status`, returns; JavaScript reads the resolved flags from `/api/v1/guest` and never
   recomputes a boundary.
2. **The status endpoint exposes the decision.** `/api/v1/guest` carries `tier`, `guest_can_vote` and
   `guest_weight_floor` beside the existing `mau`, so the live branch is observable without reading
   code or guessing from a page.
3. **Refusals are distinguishable.** A guest refused by tier gets `403 forbidden` with a message that
   names the account requirement, not `401` (no identity) and not `404` (no such thing). The shared
   `ApiError::forbidden` constructor from `vendor/polaris-core` fixes the code at `forbidden`; adding a
   bespoke code would mean editing a vendored contract. The page's existing sign-in prompt is reused
   for the same state rather than given a second sentence.
4. **A guest floor is a floor, never a bonus.** It applies only to guest identities and only when the
   tier allows them. Accounts keep reputation × role × age gate exactly as today; nobody can gain
   influence by registering a second account.
5. **The pair is still a pair.** The comparison card uses the same `GET /projects/{slug}/votes/next`
   and `POST /projects/{slug}/features/{id}/vote` as `/rank`; it does not invent a second arena,
   a second vote shape, or a second renderer.
6. **Empty states stay honest.** Fewer than two comparable features, or a voter who has judged every
   pair, must say so with a forward link. A card that renders blank with HTTP 200 is a defect.
7. **No new configuration with no reader.** Thresholds are constants in the pure function for this
   slice. An environment override may be added only with its loader, its reader and a test in the
   same commit.

## Acceptance evidence

| requirement | command | expected |
|---|---|---|
| tier boundaries are exhaustive | `cargo test -p concord-domain --lib` | `test result: ok. ... 0 failed`, with a case at every boundary |
| a guest vote gets a real floor in the open tier | targeted `concord-db` vote-weight test | weight equal to the tier floor, not `0` |
| an account vote is unchanged | same test suite | age-gated weight unchanged |
| the overview emits the vote mount | `curl -s http://127.0.0.1:8006/projects/ascend` grep for `project-vote-cta` and `rank-root` | both markers present in the served HTML (after deploy) |
| the gate is visible | browser at `/projects/ascend`, 1440×900 and 390×844 | pair card above the fold / visible without horizontal scroll |
| a guest vote is refused above the open tiers | API probe after deploy | `403 forbidden` with an account-requirement message, not `401` |

The live commands marked "after deploy" are deliberately not claimed as passed in this planning turn:
no deploy was authorized.

## Decisions put to the owner and not answered

`clarify` was called with four questions on 2026-11-27 and returned `timed_out` on all four. The
recommended options became the defaults above. Before deploying, confirm:

1. the input metric: 30-day active accounts (proposed) versus 7-day or all accounts;
2. the ladder: three tiers at 25/100/500 (proposed) versus two tiers, the estate GS-4 ladder, or owner numbers;
3. the prominent surface: inline pair on the overview (proposed) versus a reordered tab strip or a sticky bar;
4. whether this session may deploy, or only implement and test locally.

A different answer changes constants, the mount location or the rollout — none of it requires a new
architecture, so the unblocked local slice can be built while these remain open.

## Amendment 2026-11-28 — configurable participation for other instances

`clarify` was called again and the owner chose:

1. `mode = "legacy"` restores the pre-feature behaviour exactly: no tier refusals, no guest floor,
   the age gate stands. It is not "fully open".
2. Values live in a tracked instance config file read at startup, not scattered env keys.
3. Scope is per-instance only for this milestone — no per-project or per-user overrides.
4. A fresh instance defaults to graduated mode with the implemented 25/100/500 ladder and a 30-day
   MAU input.

### Config surface

| Key | Default | Meaning |
|---|---|---|
| `mode` | `graduated` | `legacy` disables tier refusals and floors |
| `activity_metric` | `mau_window` | `mau_window` (distinct non-guest actors with an audit entry) or `accounts_total` |
| `activity_window_days` | `30` | the MAU window only; the guest cap keeps its own 30-day window |
| `[tiers.<name>].up_to` | `25,100,500,i64::MAX` | inclusive upper bounds, strictly increasing |
| `[tiers.<name>].guests_allowed` | `true,true,false,false` | whether a guest may enter the arena in that tier |
| `[tiers.<name>].guest_floor` | `1.0,0.5,none,none` | floor after the age gate, clamped to the charter cap |
| `[hysteresis].drop` | `0` | how many tier levels below the current one count as a leave signal |
| `[hysteresis].samples` | `1` | consecutive readings before leaving a stricter tier |
| `overview_card` | `true` | emit the existing `#project-vote-cta` mount |

`writers_30d` is deliberately NOT offered: `crates/db/src/audit.rs:98` defines only the `moderation`
action family, so there is no canonical write vocabulary to count. An unknown metric is a load error
naming the known values rather than a silent fallback.

### Rules

- One reader per switch. All enforcement sites and `/guest` call one `participation_decision(state)`
  helper; no handler recomputes the rule and no client recomputes it from payload fields.
- `CONCORD_CONFIG` names the file. If unset, compiled defaults are used and the source is reported as
  `compiled_defaults`. If set but the file is missing, unreadable, malformed or invalid, startup
  refuses with the path and the offending value. A tracked example ships at
  `deploy/participation.toml.example`; installing it remains a deploy decision.
- Validation rejects non-increasing bounds, negative/NaN floors, a floor above the charter cap is
  clamped at use time, an unknown `mode` or `activity_metric`, and non-positive window days.
- Hysteresis is process-local (`std::sync::Mutex` inside `Arc`), so a restart resets the current tier.
  This is acceptable for a single-instance process and must be said in the config reference.
- The status payload reports the computed input, the chosen branch and the config source. Changing a
  default later is a migration for instances already running, not a silent refinement.
- Non-goals: per-project/per-user overrides, a runtime admin UI, live reload, quorum/jury, and a
  client-side tier calculation.

### Acceptance checks

- A file-backed test loads non-default values and asserts the runtime config; a typo case fails at
  load naming both the bad and known values.
- A source guard fails if any handler calls the old direct tier helper instead of the shared reader.
- One mutation per tier boundary and one on the guest floor; each must redden a test.
- Two configs differing in one line, same fixture, produce different enforcement outcomes.
- No deploy is claimed: live `/api/v1/version` stays unchanged until explicitly authorized.
