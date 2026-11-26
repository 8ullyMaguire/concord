# Concord — architecture

Measured 2026-11-26 from this repository and from `estate.toml` (`[[site]] name = "concord"`). Where the two disagree, the declaration is quoted with its source rather than silently reconciled. Repo-specific docs stay authoritative; this is the uniform map.

## Runtime processes and ports

| fact | declared value | source |
|---|---|---|
| hostname | `concord.polarisocial.xyz` | `estate.toml` |
| app port | `8006` | `estate.toml` |
| nginx port | `8063` | `estate.toml` |
| unit | `concord-rs.service` (scope `user`) | `estate.toml` |
| health | `/healthz` | `estate.toml` |
| vhost | `own`; probe `true`, assert_version `true` | `estate.toml` |

Site status in the manifest: `live`. Additional declarations: `identity = "local"`, `inbox = "off"`, `search = "local"`, `taste = "off"`, `recs = "off"`, `loops = "off"`, `media = "off"`, `comments = "off"`, `preservation = "off"`, `federation = []`, `feeds = true`, `export = "off"`.

## Data stores

SQLite via `modernc.org/sqlite` (`README.md`, dependencies section); `internal/store/` is the SQL data layer (`README.md`, layout section).

Counted from the tree: 0 SQL migration files; sources are listed in `docs/FEATURES.csv`.

## Module boundaries

Workspace/declared modules from `Cargo.toml`: `crates/embed`, `crates/domain`, `crates/ranking`, `crates/governance`, `crates/finder`, `crates/scout`, `crates/db`, `crates/app`, `crates/web`, `crates/parity`, `crates/cli`.

Top-level directories in this checkout: `.github`, `.hermes`, `.pytest_cache`, `.venv-e2e`, `crates`, `deploy`, `docs`, `scripts`, `seed`, `tests`, `vendor`.

Routes declared in the estate manifest: `capabilities = "/api/v1/capabilities"`, `auth = "/api/v1/auth/login"`, `search = "/api/v1/search"`, `feeds = "/feed.xml"`.

## Deploy chain

- No `[site.deploy]` block in the manifest for this site. See the repo's own deploy scripts/PROCESS docs for the chain.

## Verification and docs map

- `Makefile: @CONCORD_OPENAPI_OUT=$(CURDIR)/docs/contracts/openapi.json cargo test -p concord-app --lib openapi`

- Feature ledger: `docs/FEATURE-LEDGER.md` (27 rows, statuses measured 2026-11-26).
- Plan cards: `docs/plans/README.md`.
- Refusals: `docs/DECISIONS.md`.
- Current state: `docs/STATUS.md`.
- Document inventory: 300 docs files at depth ≤ 3 from this pass's count; 31 plan documents and 7 ADR records.
