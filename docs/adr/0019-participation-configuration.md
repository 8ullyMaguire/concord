# ADR 0019 — participation policy comes from one instance config file

**Status:** accepted, 2026-11-28.
**Milestone:** graduated participation, milestone 2.
**Evidence:** `docs/specs/2026-11-27-graduated-participation-spec.md` amendment 2026-11-28;
`docs/plans/2026-11-27-graduated-participation.md` milestone 2; owner answers recorded through
`clarify` on 2026-11-28.

## Problem

Milestone 1 hardcoded the activity ladder (25/100/500), the guest floors and the 30-day window in
`concord-domain` and read them from several handlers. That is correct for one instance and wrong for
other instance admins: changing a number means editing source and rebuilding. Three ways to make it
configurable were available, and a switch nobody reads is not a control.

## Decision

A single typed `ParticipationConfig` in `concord-domain` is the only source of the rule. Its values
come from a tracked TOML instance config file named by `CONCORD_CONFIG`, parsed once at startup by
`concord-app`. All enforcement sites and `/api/v1/guest` call one `participation_decision(state)`
helper; no handler and no browser code recomputes the rule.

Defaults preserve milestone 1 exactly: graduated mode, `mau_window`, 30 days, bounds 25/100/500,
guest floors 1.0/0.5/none/none, hysteresis off, overview card on. `mode = "legacy"` restores the
pre-feature behaviour (no refusals, no floor) rather than inventing a fully-open mode. Scope is
per-instance only. Hysteresis state is process-local and resets on restart. Unknown mode/metric
values and malformed files are startup refusals naming the value; an absent `CONCORD_CONFIG` uses
compiled defaults and reports `config_source = "compiled_defaults"`.

## Consequences

- Administrative changes become a file edit plus restart; no live reload in this milestone.
- The config type lives in the lowest crate that both app and web can depend on, so the overview card
  flag and the vote refusals read the same object. Adding a second flag beside it is a defect.
- A default change later is a migration for instances already running, not a silent refinement.
- `writers_30d` is not offered because no canonical write-action vocabulary exists
  (`crates/db/src/audit.rs:98` knows only the `moderation` family). Adding it needs its own decision.
- The guest cap keeps its own 30-day window; `activity_window_days` only moves the tier input.

## Alternatives considered

- **Environment keys in the `CONCORD_*` family.** Rejected by the owner in favour of a tracked
  config file; also harder to review as one coherent policy.
- **A DB settings table with runtime admin routes.** Rejected for this milestone: it adds a writer,
  authorization, audit and live-reload semantics before anyone needs them.
- **Per-project or per-user overrides.** Rejected for this milestone: two more sources of truth and
  no request for them.
- **Hardcoded thresholds with a client-recomputed display.** Rejected: the display becomes a second
  implementation and disagrees with the refusal the first time a value is changed out of band.
- **`writers_30d` as the default metric.** Rejected on evidence: the audit vocabulary cannot define
  it, so the gate would be keyed on a count nobody can state honestly.

## Verification

- `cargo test --offline -p concord-domain --lib` — config boundaries, legacy mode and hysteresis.
- `cargo test --offline -p concord-app --lib` — file-backed config test loads non-default values;
  typo cases fail at load naming the bad and known values.
- Source guard in `crates/app/src/api/identity.rs` fails if a handler calls a direct tier helper
  instead of `participation_decision`.
- Mutation each boundary and the guest floor; each must redden a test.
- Live `/api/v1/version` remains `concord-rs 0.0.0+3aabe34+vendor` until a deploy is authorized.
