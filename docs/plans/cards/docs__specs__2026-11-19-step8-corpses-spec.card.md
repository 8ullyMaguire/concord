# docs/specs/2026-11-19-step8-corpses-spec.md — plan card

Source: `docs/specs/2026-11-19-step8-corpses-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

2. Delete directories and Cargo.toml entries; regenerate lockfile; run the roadmap verification command.
3. Add the corpse check to `scripts/gate.sh`; prove RED by temporarily adding an unused vendored crate directory, then
4. Gate, deploy, live probe, docs/vault/handoff.

## Copy-pasteable code / commands

0 polaris-healthz
0 polaris-ledger
0 polaris-slug
1 polaris-authz
1 polaris-comments
2 polaris-ratelimit
51 polaris-core

## Verification command and expected output

3. Add a gate check that no remaining vendored crate has zero importers, so a new corpse fails the gate.
- D-124: the corpse gate counts importers by directory name with `-`/`_` normalisation, matching the roadmap's
4. Gate `PASS`, `corpse check: PASS — 4 vendored crates, 0 with zero importers`, `pages: 132/132 ok`.
3. Add the corpse check to `scripts/gate.sh`; prove RED by temporarily adding an unused vendored crate directory, then
4. Gate, deploy, live probe, docs/vault/handoff.

## RED/GREEN evidence

5. Stamped deploy, live version, CI green.
3. Add the corpse check to `scripts/gate.sh`; prove RED by temporarily adding an unused vendored crate directory, then
   remove it and prove GREEN.
