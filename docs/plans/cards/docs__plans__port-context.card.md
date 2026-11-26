# docs/plans/port-context.md — plan card

Source: `docs/plans/port-context.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

1. `docs/plans/port-to-profile.md` — **the ledger**. A table of rows 1…13; a row is Done only when its gate command ran and its
2. `docs/specs/port-to-profile-spec.md` — the what and why.
3. `~/code/estate/docs/adr/0011-concord-joins-the-profile.md` — the twelve decisions the owner confirmed (2026-11-13).
'^\| [0-9]+ \|' docs/plans/port-to-profile.md`; the ledger's own header says 0). What remains is not the port: it is the ten items of
`docs/reviews/2026-11-14-from-scratch-review.md` and the post-port roadmap in `docs/plans/post-port-roadmap.md`.
Progress metric the repo maintains itself: `python3 scripts/parity/routes.py` parses both trees and prints
Rust workspace `crates/`:
| `app` | Axum router + ~180 handlers in one `lib.rs` (~7,500 lines) |
| `parity` | the corpus comparer (`concord-parity --corpus crates/parity/corpus.json`) |
Probe harness `scripts/parity/probe_*.py` — 65 probes, ~1,600 assertions total. Each is a standalone Python script with a
(default `http://127.0.0.1:8108`) over urllib, and use `tests/e2e/harness.py` (`harness.connect("unused")`) to write fixtures
6. Route inventory numbers come from `scripts/parity/routes.py`, and its own regex bug (routes with a comment between `.route(`

## Copy-pasteable code / commands

# build (30–35 s incremental) and ship
cd ~/code/rust/concord
CARGO_TARGET_DIR=~/.cargo-target/concord cargo build --release -p concord-cli
scp -q ~/.cargo-target/concord/release/concord-cli thinkcentre:/tmp/concord-cli.bin

# restart it on 8108 against the production database
ssh thinkcentre 'pkill -9 -x concord-cli; sleep 1; cp -f /tmp/concord-cli.bin /tmp/concord-cli; \
  set -a; . $HOME/.config/concord/.env; set +a; cd /tmp; \
  setsid -f env CONCORD_DB_URL="$DATABASE_URL" /tmp/concord-cli serve --addr 127.0.0.1:8108 \
  > /tmp/parity-cand.log 2>&1 < /dev/null; sleep 2'

GET  /admin-ledger
GET  /badge/{}
GET  /contribute/next
GET  /lists
GET  /projects/{}/votes/next
GET  /projects/{}/work-items
GET  /scout
GET  /stats/rising
GET  /taxonomy/proposals
GET  /taxonomy/tags
POST /complaints/{}/merge/{}
POST /emergency-holds/{}/release
POST /hooks/forgejo
POST /projects/{}/arenas/{}/recompute
POST /projects/{}/field-reports
POST /projects/{}/field-reports/{}/responses
POST /projects/{}/join
POST /taxonomy/proposals
POST /taxonomy/proposals/{}/consent

cd ~/code/rust/concord                       # the port
cd ~/code/archive/concord                    # the Go reference (serving production)

python3 scripts/parity/routes.py             # go 216 / port 189 / missing 29 (19 json, 10 page)
CANDIDATE=http://127.0.0.1:8108 concord-parity --corpus crates/parity/corpus.json
CONCORD_E2E_DSN="$DATABASE_URL" CANDIDATE=http://127.0.0.1:8108 python3 scripts/parity/probe_identity.py
cargo test -p concord-db --lib               # 38 passed
cargo test -p concord-finder                 # 12 passed
git push forgejo port-rust && git push github port-rust   # both forges, same branch

## Verification command and expected output

1. `docs/plans/port-to-profile.md` — **the ledger**. A table of rows 1…13; a row is Done only when its gate command ran and its
**Ledger state today: 0 rows open, 0 blocked.** All thirteen rows are Done, each with its gate quoted in the body below (`grep -cE
| 13 | P7: cutover — Rust binary serves the domain, unit swapped, gate 17 green | not started |
- **No invented rows, numbers, or gate output.** A green build, a 200, or a passing suite is not proof of a behaviour.
| `governance` | quorum and gate arithmetic, `Role::parse` |
  probe); alternatives arenas; the identity cluster (guest, consent gate, login, logout, fold-on-login).
3. implement only to that part's gate;
6. commit with the gate line in the message, push to both forges, write a ledger entry with the date, commit and quoted output.
6. **Webhook** — `POST /hooks/forgejo` (shared-secret authenticated; the only route exempt from the consent gate besides auth).
from the Rust binary with estate gate 17 green and no `reason` on the row.
- **The row is not one unit of work.** Row 11's stated gate ("corpus + `stats_e2e` and feed parse; estate gates 4, 5, 47") does
  not decompose, so each of the 57 parts invents its own gate, fixture plumbing, controls, commit and ledger essay.
- argon2id parameters are the Go's: m=65536 KiB, t=1, p=2, 32-byte output, 16-byte salt, PHC string, so either side can verify.
- Vote weight = reputation × role multiplier, then expertise (solutions only, tag-scoped), then **account-age gate last** —
- The port's gate for it is a **differential probe**: the same seed and the same answers into the live Go and into the port,
- A probe that cannot fail is not a gate: the diversity penalty 0.7→1.0 **passed** the differential probe, because the live
  catalogue's first three questions never repeat a family; the rule now has a hand-built unit test that does fail under mutation.
| batch | routes/work | gate |
| H | row 13: unit swap, tunnel, version probe, gate 17 | `curl …/api/v1/version` served by Rust; gate 17 green |
2. Should the ledger's per-part essays be capped (gate line + commit + one quoted line + dated decisions) to stop it growing

## RED/GREEN evidence

| 13 | P7: cutover — Rust binary serves the domain, unit swapped, gate 17 green | not started |
- **No invented rows, numbers, or gate output.** A green build, a 200, or a passing suite is not proof of a behaviour.
from the Rust binary with estate gate 17 green and no `reason` on the row.
- A probe that cannot fail is not a gate: the diversity penalty 0.7→1.0 **passed** the differential probe, because the live
| G | row 12b: the 11 browser suites, fixtures migrated to `harness.connect` | suites green |
| H | row 13: unit swap, tunnel, version probe, gate 17 | `curl …/api/v1/version` served by Rust; gate 17 green |
   instead of a 35-second rebuild — accepting that a mutant switch ships in the release binary?
cargo test -p concord-db --lib               # 38 passed
cargo test -p concord-finder                 # 12 passed
Two probes are red **by design** and are row 12's: `probe_s5_feeds` (drives `/projects/{}/feed.xml`, a page route, outside
- 65 probes; ~1,600 assertions; 2 red by design (row 12).
