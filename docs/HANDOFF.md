# Concord — handoff

**Updated 2026-11-14, after the cutover.** Read this page in this order, and stop when you have what you need:

| if you want | read |
|---|---|
| what is live, and how to prove it | this page, below |
| what is left, and in what order | `docs/plans/post-port-roadmap.md` |
| what would be done differently | `docs/reviews/2026-11-14-from-scratch-review.md` |
| how the move onto the estate profile went | `docs/plans/port-to-profile.md` (ledger, rows 1–13, all Done) |
| the Go product as it stood before the port | the rest of this file, which is **historical** from the marker below |

## The state of the instance

**The Rust binary serves `concord.polarisocial.xyz`.** `concord-rs 0.0.0+<sha>`, unit `concord-rs.service` (user unit),
binary `/home/alvaro/concord-deploy/concord-rs`, source `/personal/documents/code/rust/concord` (branch `port-rust`),
PostgreSQL. Confirm in one command, never from memory:

```sh
curl -s https://concord.polarisocial.xyz/api/v1/version    # "concord-rs 0.0.0+<sha>"
systemctl --user status concord-rs.service --no-pager | head -3
```

**The Go service is stopped and no longer starts at boot.** `concord.service` plus `~/.local/share/concord/concord.db` is the
rollback, one `systemctl --user start concord.service` away.

This matters after a **reboot**, and it was wrong until 2026-11-14: while `concord-rs.service` was *disabled* and `concord.service`
was *enabled*, restarting the host would have brought the **Go** service up on port 8006 and left the Rust binary down — a rollback
nobody asked for. Corrected in the same session:

```
systemctl --user enable  concord-rs.service
systemctl --user disable concord.service concord-healthsync.timer concord-proposalsweep.timer
→ concord-rs.service enabled, concord.service disabled, both Go timers disabled and stopped
```

Linger is `yes`, so user units do start at boot. Verify with `systemctl --user is-enabled concord-rs.service` → `enabled`.

The Go database still knows more than the live one about repository identity (23 projects with a `repo_url` against 5 in PostgreSQL)
— the discovery in the review, decision 4 — and that is now a static fact rather than a moving target, because nothing writes to it
any more.

## What is left is shape, not features (2026-11-15)

The post-port roadmap is closed (rows open 0) and both of its blockers are outside the code. What remains is implementation
debt, measured in `docs/reviews/2026-11-15-implementation-critique.md` and sequenced in **`docs/plans/refactor-roadmap.md`** —
whose status table is the ledger. The three numbers to know before touching anything:

```
wc -c crates/app/src/lib.rs            # 427 KB, 217 handlers, 179 routes, one file
grep -c 'bearer_user' crates/app/src/lib.rs   # 122 — authentication is opt-in per handler
grep -rho 'sqlx::query!' crates/db/src/*.rs | wc -l   # 0 of 330 queries are compile-checked
```

Step 1 of that plan (a policy table, extractors, a startup assertion that no route boots without a policy) is the highest
value per hour in this repository. A route added before it lands can be reachable without authentication and nothing will
say so.

## What landed after the cutover (all 2026-11-14)

| commit | what |
|---|---|
| `03c38ef` | `concord_ranking::lifecycle` — stage derived from measurements, twelve tests |
| `0e63f90` | `stage` / `stage_because` on every project shape |
| `99de031` | the stage on `/`, `/projects` and the project page |
| `7e116ea` | three vacuous assertions replaced; `project.js` committed (it was deployed and uncommitted) |
| `0ef6305` | `/projects/new` — intent first, form second — **and the guest who could create projects (403 now)** |
| `80f5155` | `hydrate` fills a project's name and URL, so an intent answer is usable |
| `1b0dd9c` | `projects.ai_involvement` declaration (`human`/`assisted`/`generated`/`audited`/NULL), badge, `PUT …/ai-involvement` |
| `f44eee4` | `seed/forge_repos.json` in this tree, applied with `forgeseed` (5 of 73) |
| `a169293` | `dormancysweep` + weekly timer, idempotent, marks the act not a column |

## How to verify anything on this page

```sh
cd /personal/documents/code/rust/concord      # on thinkcentre; ~/code on the workstation is the same tree over sshfs
cargo test -p concord-db --lib                # 42 passed
cargo test -p concord-ranking -p concord-finder -p concord-scout
python3 scripts/parity/routes.py              # every Go route answered
python3 scripts/parity/probe_pages.py         # 136/136, against CANDIDATE=https://concord.polarisocial.xyz
python3 scripts/parity/probe_project_segments.py   # 86/86
CONCORD_E2E_CANDIDATE=/home/alvaro/concord-deploy/concord-rs \
  scripts/parity/e2e_candidate.sh tests/e2e/<suite>.py -q
cargo run --release -p concord-parity -- --corpus crates/parity/corpus.json   # 0 disagreed of 21
```

Nine browser suites are expected green: `feature_e2e` 15, `milestones_e2e` 5, `rank_links_e2e` 4, `audit_e2e` 11,
`consensus_e2e` 15, `project_panels_e2e` 26, `lifecycle_e2e` 8, `new_project_e2e` 6, `ai_declaration_e2e` 7.

## The three things that will bite the next session

1. **There are no migrations.** `crates/db/sql/0001_baseline.sql` is the schema and there is no runner; this session added a column to
   the baseline *and* to the live database by hand. A change that only edits the baseline works on a fresh database and fails on the
   running one. This is the first thing to build.
2. **Health is frozen.** `concord-rs healthsync` needs `--from <measurements.json>` and nothing produces it, so every health number, the
   `mature` stage and the scout's `avoid` rule read a stale value. The Go binary used to scrape the forges; the port moved the scraping
   out and left the slot empty.
3. **68 of 73 projects state no repository**, so no project can be shown dormant and none can be shown mature. 23 are already stated in
   the Go database and have never been copied forward — that is mechanical work, not a decision.

## Blocked, and on whom

- **68 project upstream URLs** — on the owner (or a statement that some projects have none, which is also an answer). Everything else in
  `docs/plans/post-port-roadmap.md` step 5 waits on it except the sweep, which is built and scheduled.

---

## The Go implementation, as it stood before the port (historical)

Everything below this line describes `internal/…`, chi, SQLite, `make verify` and the Go deployment. It is kept because the rollback
binary is that code, and because the spec below is still the best description of *what the product is*. Do not read it as the state of
the running service.

**READ THIS FIRST — the port is the work now (updated 2026-11-14).** The product has not changed; it is being moved onto the
estate profile (Rust/Axum + PostgreSQL + SvelteKit + the family's crates) as a strangler while the Go service keeps serving
`concord.polarisocial.xyz`. The only state list is the ledger: **`docs/plans/port-to-profile.md`**. The compressed situation,
the reading guide for what remains, and the traps already paid for are in **`docs/plans/port-context.md`** — read it before
anything in this file, which describes the Go product as it stood before the port began.

Where the port stands: rows **11, 12 and 13 open, none blocked**. Row 11 has landed 57 parts and 189 of 216 routes
(`python3 scripts/parity/routes.py` is the count); 19 JSON routes remain, clustered as rows A–E in `docs/plans/port-context.md`
§13 and §22. Row 12 is the SvelteKit frontend plus eleven browser suites. Row 13 is the cutover.

Everything below this paragraph is the pre-port handoff for the Go product, kept because it is still the best description of
what the product does and why. Do not plan from it — plan from the ledger.

---

For the implementing agent taking over from here. Read this, then
`docs/PLAN-r4.md`, then `docs/concord-spec-r4.md` (§2, §4, §5, §6, §8, §15–§17),
then `docs/ARCHITECTURE.md`. `docs/PLAN.md` covers the pre-r4 milestones (all
complete) and `docs/concord-spec.md` is superseded — do not plan from either.

**Where this stands (2026-11-12, end of day).** The public instance answers the
`pre-merge-2026-11-05-63-g313b4ee` build at schema 39 — both live walks were run on it
(`REMAINING` §45.5 the inbox, §46 the consensus phase). `master` is three commits ahead of that
build and all three are docs: the walks, the handoff, and the V6 spec+plan. `forgejo/main`,
`github/master` and `github/main` are in sync with `master`. Everything built this day is live:
R16/R17/R18 intake modes, milestones, roadmap and dependencies; the complaint detach; the
notification inbox; the healthsync per-host credential fix; and the consensus phase repair.

**The next thing is a PORT, and it starts at M0**: Concord moves onto the estate profile —
Rust/Axum, PostgreSQL, SvelteKit, `polaris-id`, the family's crates — as a strangler in five
slices. Spec `docs/specs/port-to-profile-spec.md`, plan `docs/plans/port-to-profile.md`, decision
record `~/code/estate/docs/adr/0011-concord-joins-the-profile.md`. All twelve decisions were
confirmed by the owner on 2026-11-13. **V6 (milestone consensus) deliberately waits** and is
built as the first feature on the new engine — unless the port slips past six weeks, in which
case it ships in Go first.

(Historical, 2026-11-12.) Built and deployed that day: **R16/R17/R18** — per-project intake modes, milestones, the
roadmap and feature dependencies (`REMAINING` §43, live walk in §43.5) — the
**complaint detach** that closes the one idea `§43.2` had recorded as half-shipped
(`REMAINING` §44, live walk in §44.1), the **notification inbox** (`§45`), and the repair of the
**consensus phase** (`§46`): 87 features claimed to be deciding while `consensus_calls` held
none, and a feature with a real call never left `discussion`. A call now moves its feature into
`consensus`, an outcome moves it on (sent-back returns it to `discussion`, not `rejected`), one
open call per feature answers 409, and the 87 parked rows are openable again — deliberately not
rewritten, because a bulk status write is the act that caused the problem.

The filed inventory now stands at **26 of 29 drafts shipped, 2 not built, 9 rejected**:

- **A consensus call over a milestone as one unit** (V6) is the one product idea with no
  code. It needs a new arena kind, its own weighting and a charter read — the shape of the
  solution arena, not a route. That is the next product milestone.
- **Milestone-scoped WIP** is deliberately not built: a column's limit is a claim about the
  project's capacity, and a limit scoped to one milestone would be several times too
  generous, while enforcing it per query string would make one column mean two things.
- The 9 ideas scored below 6 (V3–V5) stayed rejected, with the reason in their bodies.

**§8 shipped (2026-11-12, later the same day).** The author is now told: an inbox at
`/notifications` with a server-rendered unread numeral in the header, written in the same
transaction as the decision (`docs/specs/notification-spec.md`, `REMAINING` §45). Two things were
owed and one is now done.

**Two things are still owed, and both are decisions rather than work:**

1. **`CONCORD_FORGE_TOKEN` is SET** (a GitHub PAT in `~/.config/concord/forge-token.env`, the
   unit's EnvironmentFile). Setting it exposed a defect worth knowing: the fetcher sent that one
   token to EVERY forge, so Forgejo answered 401 `user does not exist` for all 17 of its
   repositories and the pass went from "failed 0 of 23" to "failed 17 of 23". Credentials are now
   per host (`CONCORD_FORGE_TOKEN` = GitHub's, `CONCORD_FORGE_TOKENS=host=token,...` for anything
   else) and an unlisted host gets no header. After the fix the same pass synced 23 of 23.
   **Still open**: 4 private GitHub repositories need the token to have access to them, and a
   private Forgejo repository needs its own entry in `CONCORD_FORGE_TOKENS`.
2. **R12's review half has never fired**: push events are proven end to end (`forge_events`), and
   `pr_review`/`pr_comment` need a real pull request and review by a SECOND person on one of these
   repositories before `newcomer_sample` stops being 0. Nothing here should synthesize that — a
   self-review would write a number that means nothing.

**Nothing is committed-but-undeployed and nothing deployed is unproven.** The five gates all
answer green on this commit: `make verify`, `make gates` (mutation, 0 survived), `make e2e`
(`326` tests collected across `28` suite files — the runner prints its own count), the UI
mutants (all killed), and `make docs-check`.

**What the last gates run cost, and found.** `make e2e` had not been run since these passes,
and it does not run inside `make gates` (gates is the mutation half; `verify` is the static
half). Running it answered `No module named pytest` on the harness selftest, because `python3`
on this PATH is a venv without it — the suites need `E2E_PYTHON=/usr/bin/python3`. Behind that
sat two numbers nothing else reads: the tracker claimed 311 e2e tests in 25 suite files and
the tree collects 322 in 27. A green mutation gate and a red suite harness coexisted for a whole
day because each was run with a different interpreter, and that is worth remembering before
trusting a summary line.

Historical, for the ordering argument only: R12–R15 were merged but undeployed until 2026-11-12, and
Q5's data half was 31 slugs from mechanical before §39 took it to 23 measured repositories of 73.

**Moderation M1 is built and deployed (2026-11-11).** The arena-removal request is served:
`POST /api/v1/projects/{slug}/moderation/arena/remove` and `.../arena/restore`, one append-only
audit act each, with migration `0034` (the live database is at schema 39). Permission is
`users.trust_level >= CONCORD_MOD_TRUST_MIN` (default 1) **or** project role `reviewer`; measured
on the instance, 88 accounts sit at 87×0 and 1×1, so the trust half means "the owner and whoever
the owner promotes" and the role half is what lets a project moderate its own arena. The idea is
never deleted — the entry row goes, the status becomes `rejected`, and the reversal restores the
prior status and the entry's four numbers from the log. The feature page carries the panel
(`assets/js/moderation.js`), which probes with `confirm:false` and reads 400-as-permitted,
401/403/404-as-refused because no endpoint names the viewer's role.
**M2 shipped as the curation queue (2026-11-11).** `/curation` is one filterable list over every
reviewable kind in the instance — taxonomy proposals, strategic-weight proposals and moderation
acts — with a Queue/Log toggle, a `(created_at, kind, id)` keyset cursor, and a vote per row that
dispatches to the decider that already owns that kind (`store.VoteOnCuration`). Migration `0035`
adds `act_reviews` (endorse/contest of an act, one row per reader, applies nothing) and the view
`curation_votes`. Reads: `GET /api/v1/curation`; writes: `POST /api/v1/curation/{kind}/{id}/vote`,
which answers **202** when a consent is recorded but the quorum is not met. Plan
`docs/plans/curation-queue.md`, cost and debts `docs/REMAINING.md` §36.
The queue carries `can_vote` per row (a hint; every route re-checks) and marks a row contested at
`CapDisputeQuorum`. Its browser suite is `tests/e2e/curation_e2e.py` (5 tests) -- it found four
defects the Go gates could not see, all four recorded in §36.5.
The per-project audit page now carries the same half: a row renders the act's **reason** (not the
`detail` JSON), marks `undone` / `reversal of #N`, and offers an inline Undo that asks for a reason
first, gated on `can_undo` from the same permission pair the route uses (`mayModerate`, extracted
from `permitModeration`). `audit_log.undoes` plus an `EXISTS` give both directions of a reversal in
one read. Suite: `tests/e2e/audit_undo_e2e.py` (3 tests, §37).
Proposal expiry shipped next (§38 in REMAINING, §11 in the moderation spec): `cmd/proposalsweep`
under `concord-proposalsweep.timer` (daily 03:20 UTC, installed AND enabled by `make deploy-admin`)
marks pending proposals older than `CONCORD_PROPOSAL_TTL_DAYS` (default 30, `0` disables) as
`stale`, one audit act each with a NULL actor, and the queue stops listing them. It does not
withdraw: `withdrawn` would put a decision in the proposer's mouth they did not make.
Q5's data half shipped as §39: `scripts/build_forge_repos.py` (+ `make forge-seed`) rebuilds
`seed/forge_repos.json` from the catalog and the forges, verifies every URL before writing it,
and refuses to write at all when a forge answers 403 (`--offline` rebuilds from the database
instead). The seed went from 5 to **23 of 73** verified repositories; `forgeseed` applied 20. The
same pass fixed two ingest defects: `contributors` read 0 for every Forgejo repository whose commits
are not linked to a forge account (now falls back to the commit's own email/name), and a 403 rate
limit failed the whole job (now `deferred`, exit 0; a 404 is never softened). `make deploy-admin` no
longer disables the timers it installs, and `concord-healthsync.timer` is enabled.
**M3 shipped next (2026-11-12, §40).** `/ranking` rows carry a "Moderate" link for a reader the
SERVER marks as having standing — `handleRankingPage` calls `mayModerate` and renders one
`data-can-moderate` attribute, so the page costs no probe per row and a contributor sees what an
anonymous visitor sees. `/rank` cards link to their own idea page from the card head, with the vote
buttons untouched. `?kind=moderation` filters the audit read from the queue's own act vocabulary, and
an unknown kind is a 400 naming the kinds rather than an ignored parameter that would render the
whole log. The project tab now reads "Modlog" (spec §7's last bullet, which no milestone had
claimed). Browser suites: `tests/e2e/rank_links_e2e.py` (4) and `tests/e2e/audit_e2e.py` (11).
Still owed: a forge token (`CONCORD_FORGE_TOKEN`) so the four private repositories can be seeded and
GitHub's anonymous window stops being shared, and telling the affected author anything at all (§8 of
the spec, the weakest part of v1 — no inbox exists). Spec
`docs/specs/moderation-spec.md`, plan `docs/plans/moderation.md`, estate verdict
`~/secondbrain/10-Projects/polaris-estate-moderation-2026-11-11.md`.
Two facts the plan turned on, both still true: `RemoveArenaEntry` had no caller before this, and
`internal/ledger` is a Go mirror of `polaris-ledger`'s rules, not a parallel design.

The product decision behind the consensus page fix (`REMAINING` §35) is the other number
worth carrying: **0 consensus calls on the instance against 87 features in the
`consensus` status**. Either calls get opened from the arenas the ranking already chose,
or those statuses are wrong.

**Superseded (2026-10-16, ninth pass): "What is left is `docs/REMAINING.md` §21.6".**

Everything before it in that file is history, and §1/§4/§11 are explicitly marked
superseded — §11's "nothing else is outstanding" was verified by hand and was wrong
twice over. If a tracker and the tree disagree, the tree wins and the tracker is the bug.

**Superseded (2026-10-30): "Next milestone: R9 — repository identity and health ingest".**
R9's code half shipped that day (`0031_repo_identity.sql`, `cmd/forgeseed`, `cmd/healthsync`,
the timer units); what is missing is its data half, Q5, described above. The old paragraph
said `projects` has no repository column at all — that is no longer true and was the reason
it was worth writing down then.

**Second strand, same day: R13–R15 — instance statistics (§4.13,
`docs/specs/instance-statistics-spec.md`).** The rule that came out of the measurement pass:
no aggregate is published without its provenance split and its `n`, decision **latency** is
the headline rather than volume (925 of 1,874 features have no `create_feature` audit row, so
throughput is a property of the seed script), and history goes in a daily snapshot table
because a table rebuild would otherwise rewrite the past.

**§6.5's decision record was made unwritable by §6.8's close** (§21). The close writes the
verdict and sets `status='closed'`; the route that writes the ADR refused any call that was
not `open` — so the record could be written only by NOT closing the call, while the page
offered the close and nothing else. Both orders work now: the verdict stays on `result`,
the decision lands on `outcome`, and a second decision is still refused. The record also
carries **the ranking the decision was made against** (§21.2) — §6.5's "the ranking is the
fallback chain", so the runner-up is marked as the pre-agreed fallback and "why this and not
the runner-up" is answerable from the record instead of from memory. Found in the same
pass: `/outcome`, `/fallback` and `/hold` all had handlers, store tests and **no reader**
(hidden by a coarse reader-inventory row that any page reading a call satisfies — the
fourth, fifth and sixth time that shape has cost this repository); the hold handler did not
check that the call belonged to the project in the URL, so a hold's grounds were readable
through any project's URL; recording an outcome required only a session although it closes
the call and moves the board; and it ignored §6.6's hold, which made the pause walk-able by
choosing a different menu item.

**§6.6's override is now the second window the spec describes** (§20, spec:
`docs/specs/override-window-spec.md`). §19 had made a first-window close compute the
override inline, which left the second window redundant and unbuilt (§19.9 item 1);
building it forced a question nobody had asked, and the answer changed a shipped rule.
The override ratio used the DECISIVE denominator while §6.6 says "≥ 80% of non-abstain
participants", so `5 consent / 6 stand_aside / 1 block` could override a block at 0.833
while its support of 0.42 was below the floor an ordinary pass must clear (§20.2 — the
mutation that restores it is in `internal/governance/consensus_mutants.json`). The window
now decides, the close only records, and the note §6.6 requires is required by the VERDICT
and refused before any write (§20.3). Found on the way: the close judged calls by the
governance model's DEFAULT charter rather than the project's own, or by an error it
swallowed and a project-0 charter with a vacuous quorum (§20.4).

**§6.6's override left no record, and a call could be closed from the page** (§19).
Three defects in the same pass, one shape: a rule that existed and nothing enforced. The
close computed `accepted_overridden` and never wrote `result`, so a closed call rendered
with no outcome and the objection it was accepted over stayed open (§19.1); the close
route asked only for a session, so any account could fix any project's call's result,
and no reader called it at all (§19.2); `POST /position` and `POST /objection` asked for
nothing but a session too, so a stance from outside §8.2's eligible pool met quorum and
moved both ratios, and a stranger's block was a stranger's veto (§19.3). Found on the
way: the objection `resolution` column was write-only (§19.4) and the close response
carried PascalCase keys a browser cannot read (§19.5). Spec:
`docs/specs/consensus-page-spec.md` §5.3.

**§5.7's merge gate now runs** (§16). It was implemented, unit-tested in
`governance`, and called by nothing: `ExecuteMerge` required only a non-zero actor id
and then shipped the feature and closed its complaints, in a charter that says two
collaborators must confirm it first. Six of the eight tests written for it failed
against the pre-fix tree (zero confirmations merged; a non-member merged; an author
self-confirmed; another project's request merged through this project's URL; the list
carried no gate; two contributors satisfied a reviewer requirement). The page
`/projects/{slug}/merge` is the reader the four endpoints never had. Spec:
`docs/specs/merge-gate-spec.md`.

**Two pages landed in this pass** (§15, §16): the criteria comparison table and the
merge queue. `composite rank` is now the last API surface with no reader of its own.

**The one question in `docs/QUESTIONS.md` is answered** (Q1, the browser session: a
`concord_nav` cookie, honoured only on a non-API GET). Do not re-litigate it; §14.2
has the property that keeps it from being a CSRF hole, and the tests assert both
halves. The tracker's §6/§13 items about routes with no reader are the real work
left: `merge requests`, `criteria` and `composite rank` have handlers, guards and
store tests and no page.

## What exists right now (verified 2026-10-16; `git rev-parse --short HEAD` is the
tree these numbers were measured against — a hash written here is stale the moment it
lands, which is why this file does not carry one)

> The per-milestone detail below is from 2026-10-02 and is **frozen history**, not
> current state. What is true now is the two tables at the end of this file and
> `docs/KNOWN-ISSUES.md`.

Measured, not remembered: `make verify` green, 1296 tests, schema 39, 91 tables,
39 migrations, 15MB CGO-free binary. If a number here disagrees with the tree,
the tree wins and this file is the bug.

The **public instance** runs this build too, as of 2026-10-16: `concord.polarisocial.xyz`
is the cloudflared tunnel to thinkcentre's systemd user unit `concord.service` on
`127.0.0.1:8006`, deployed from thinkcentre (not from the laptop, whose `concord` is a
separate instance on the same port). It went from `v0.4.0-voting-56-g3ffae12` (67 commits
behind) to `v0.4.0-voting-123-gae1e210-3-g6921056` (commit `6921056`), migrations 22 → 26,
DB and binary both backed up first, and its two embedding indexes backfilled to 100%.
Details: `docs/REMAINING.md` §22.8–§22.9.

- **Revision 4 is partly built.** `docs/concord-spec-r4.md` is the current spec;
  `docs/concord-spec.md` is two revisions stale. Milestone state is in
  `docs/PLAN-r4.md` — read that before planning anything.
- **Arenas (R1) shipped.** `0017_arenas.sql`; `internal/store/arenas.go`.
  Ranking is generalized over `(arena, entity_type, entity_id)`, so the same vote
  log now scores both feature pairs and solution pairs. 70 arenas live.
- **Solutions (R2/R3) shipped.** `0018_solutions.sql`; `internal/store/solutions.go`
  and `consensus_solutions.go`. Six types, forks, coverage claims with challenge
  and uphold, κ=200.
- **Consensus gating (R4) is partial.** `0019_solution_consensus_calls.sql`. The
  gate and the agenda exist; **`decision_records` does not**, so the ADR §6.5
  requires on close is unimplemented. (Unchanged by R16/R17/R18: those added milestones, not
  release-gating.)
- **Embeddings shipped but need a manual backfill.** The live instance's index was
  backfilled to 100% on 2026-10-16 (feature 284 embedded, project 1 — REMAINING §22.9),
  so the check below is now a maintenance habit rather than a known gap.
  `0016_embeddings.sql`,
  `internal/embed/` (hashed + ollama backends), `internal/store/embeddings.go`,
  `internal/httpapi/duplicates_test.go`. Duplicate detection searches the whole
  instance, not one project (§6.1). `cmd/embedbackfill -status` — if it says 0.0%
  the index is empty and every semantic feature is silently inert. This bit us
  for a full milestone: the code was correct and the index had never been built.
- **Eligible collaborators (§8.2) shipped** in `internal/store/eligibility.go`:
  five qualifying routes plus a role floor, inside a 365-day window. Two clauses
  are unimplementable against the current schema and are stated as such in the
  source ("seated by charter consensus"; "agents are excluded").
- **Shipped 2026-10-03:** field reports and capabilities — migrations, stores,
  read endpoints (`/api/v1/projects/{id}/capabilities`,
  `/api/v1/projects/{id}/field-reports`), and both project-page panels, with
  API, script and Playwright coverage. See `docs/specs/phase3-spec.md` §4.4.
- **Still not started:** R6 Scout.
- **Shipped 2026-10-30:** R10, the work-item contract (`0030_work_items.sql`).
  `features.difficulty`/`time_budget_minutes`/`needs_mentor`, `origin` on features and
  complaints, and `work_item_claims` with a partial unique index for one live claim.
  `GET /projects/{slug}/work-items`, `PUT /features/{id}/work-item` (maintainer),
  `POST|DELETE /features/{id}/claim` (contributor), plus the project-page panel.
  Known gap, recorded rather than closed: **`origin` reads `unknown` for every
  pre-existing row** because 925 of 1,874 live features were seeded through the same HTTP
  surface a person uses, and `cmd/originbackfill` is not built. R11 (the feed) and R13
  (census) both read that column, so the gap is load-bearing, not cosmetic.
- **Untouched by r4:** `internal/store/lists.go` and `requests.go` still use
  their own vote tables rather than arenas. Ranks fine; it just means those two
  surfaces are not comparable with features or solutions in one leaderboard.

## Structure

See `docs/ARCHITECTURE.md` "Package map" — that is the single source
of truth for the layout. `internal/store/` now has one file per domain
(26 files, 15 with tests) and
`internal/httpapi/` has 18 files with 20 test files. Newer domains:
`internal/embed/` (two backends behind one interface) and
`internal/store/arenas.go`, `solutions.go`, `embeddings.go`, `eligibility.go`,
`expertise.go`, `strategy.go`, `holds.go`, `taxonomy.go`.

If you add a domain, add its test file too — the store has consistently paired
them since arenas landed.

## Environment facts

- Project root: `~/code/projects/concord` — this is an sshfs mount to
  thinkcentre's pool (`~/mnt/thinkcentre/personal/documents/code/...`).
  Builds are fine (Go caches live on local disk); don't be surprised by
  slower file ops.
- Go 1.27.1 installed via pacman. Forgejo reference clone:
  `~/code/upstream/forgejo` (shallow, 2026-09-16).
- Never put live SQLite on the NFS pool — the default DB path is local
  (`$XDG_DATA_HOME/concord/concord.db`); tests use `:memory:` DB with
  migrations (`db.Open(":memory:")` + `db.Migrate()`).
- Default listen address `127.0.0.1:8006`.

### Guest interactions, and the two knobs that control them

Two `CONCORD_*` variables, both read once at start-up (`internal/httpapi/guest_handlers.go`):

| variable | default | meaning |
|---|---|---|
| `CONCORD_GUEST_MAU_LIMIT` | `1000` | how many monthly active **accounts** the instance may have before guest interactions close. `0` switches guests off entirely; a negative value is treated as `0`; a value that is not a number is ignored with a log line, because taking the whole instance down over a threshold is worse than the default. |
| `CONCORD_CONSENT_VERSION` | `1` | the version of the cookie notice a visitor must have accepted. Bump it when the notice text changes, which re-asks everyone. |

MAU is `COUNT(DISTINCT actor_id)` over the last **30 days** from `audit_log`, excluding
guests — that window is a named constant, not a variable, because 30 days is the
definition of the word rather than a policy knob. The guest limit is checked at BOTH
ends: when an identity is minted, and on every write a guest makes, so an instance
that crosses the limit while somebody is mid-session stops serving them.

`GET /api/v1/guest` is public and says where the instance stands
(`{allowed, mau, limit, window_days, guests, stale_guests, consent_version, consented}`),
so a page can explain a closed door before a visitor tries the handle.
`stale_guests` is the operator's number for the retention decision nobody has made yet:
guests older than the window that were never folded into an account.

**Guest/trust policy decision, 2026-11-23 (delegated best judgement).** The two knobs are thresholds, not policy.
Policy lives in the superseded `concord-spec.md` §4 (historical): a guest is read-only, a User may file and comment, and quorum/consensus rights
start at Contributor. Accepted consent is what lets a guest perform the read-only-plus-filing surface; it does not
grant voting, deciding or merge confirmation. Stale guests are removed after the same 30-day window unless folded
into an account — that is the retention decision, and a test should prove it. No new `CONCORD_*` interaction knob
may be added without a matching §4 capability row; a configuration value is not a substitute for deciding who may
file, vote or decide. Acceptance for follow-up work: a test ties each guest write route to a §4 role, and a test
proves a stale guest is removed after 30 days.

## Commands

```
make verify    # vet + test + build — REQUIRED green before every commit
make test      # go test -timeout 300s ./...
make run       # go run ./cmd/concord (respects CONCORD_DB / CONCORD_LISTEN)
make build     # bin/concord
make deploy    # build -> stop -> copy -> start -> healthz verify
go run ./cmd/embedbackfill -status   # embedding index coverage per kind
```

Quick API tour:

```
curl -s localhost:8006/api/v1/healthz
curl -s -X POST localhost:8006/api/v1/projects -H 'Content-Type: application/json' \
  -d '{"slug":"demo","name":"Demo"}'
curl -s -X PUT localhost:8006/api/v1/projects/demo/tags -H 'Content-Type: application/json' \
  -d '{"tags":["governance"]}'
curl -s 'localhost:8006/api/v1/search?tag=governance&min_health=0.5&sort=health'
curl -s localhost:8006/api/v1/hooks/forgejo -X POST \
  -H 'Content-Type: application/json' \
  -H 'X-Gitea-Event: push' \
  -H 'X-Hub-Signature-256: sha256=...' \
  -d '{"repository":{"id":1,"full_name":"owner/repo"},"pusher":{"login":"user"}}'
```

Quick web tour:

```
# Visit http://localhost:8006/           — homepage
# Visit http://localhost:8006/search     — search form
# Visit http://localhost:8006/projects   — project listing
# Visit http://localhost:8006/projects/demo/board — kanban board
```

## Things that will bite you (learned the hard way here)

1. **MaxOpenConns(1) + open cursor = deadlock.** `SearchProjects` closes
   its rows explicitly before faceting. Never query while a cursor is
   open; keep the 300s test timeout so hangs fail instead of hanging CI.
2. **FTS5 rows are rebuilt on write** by `ReindexProject`. If you add a
   searchable field, update the reindex and its test.
3. **FK columns with "optional" ids:** pass `NULL`, not `0`.
4. **Glicko-2 chord:** Don't touch the solver without rerunning
   `TestRateGlickmanExample`.
5. **vet parses `%` in test failure strings** — write "50 pct", not "50%".
6. **Rate limiter is global in-memory.** Tests must reset `limiter.visitors`
   or use `origLimiter := limiter; defer func(){ limiter = origLimiter }()`.
7. **An unbuilt embedding index looks exactly like working code.** Nothing warns
   you that the index is empty, and duplicate detection still returns a
   well-formed `{"similar": []}`. Assert on the row count, not on the shape of
   the response.
8. **Do not trust a doc comment as evidence the caller uses it.** The store's
   `FindSimilar` documented instance-wide search and the filing path passed a
   project id anyway, for a full milestone. Read the call site.
9. **A comment that names a hazard is not a guard.** `auth.js` wrote
   `localStorage.setItem('concord.token', …)` itself, under a comment explaining that
   repeating the literals is how it and `session.js` drift apart and a person ends up
   "signed in" to a header that cannot see the token that signed them in — and then
   the guest mint in `consent.js` copied the same two lines. Nothing failed, because
   both writers were correct; the hazard is what the next writer does. The write path
   now lives in `session.js` (`store`/`clear`), and
   `TestOnlySessionOwnsTheSessionWritePath` fails if any other script writes the
   session keys, in both directions (removing the write path from `session.js` fails
   too). Note what the same pass did to `pages_test.go`: it had pinned the old
   MECHANISM (`auth.js` must call `.refresh()`), so it went red for the improvement and
   would have gone green for the defect. Assert the property, not the call.
10. **A reachability gate's anchor can be satisfied by the WIRING.** `readerInventory`
   rows assert that the named script CONTAINS the anchor string, and the first version of
   the two complaint-verdict rows used `"data-reject"` — which appears twice: once in the
   renderer and once in the click wiring (`[['data-validate','validate'],['data-reject',
   'reject']]`). A mutant that deleted the button left the gate green. Anchor on the
   RENDERED MARKUP (`data-reject="' + esc(c.id) + '">Reject as spam</button>`), or the row
   cannot tell a control that renders from a control that is merely mentioned. This file
   already warned about the same shape for `"/complaints/"`; the trap is the anchor, not
   the path.
11. **A refusal that renders nowhere is worse than no control.** The verdict buttons
   report a failed POST through `setStatus(complaintForm || featureForm, …)`, and BOTH
   operands are `null` on a page that renders neither form, so `form.querySelector` threw:
   the reader was told nothing and the console carried a `TypeError`. Refusals now render
   on the card, next to the control (`showCardRefusal`), and `setStatus` tolerates a
   missing form. Assert the refusal text, the role it names, no JS exception, AND that the
   row was not written — "no console errors" would also pass if the click never fired.
12. **A route with `{project_id}` in the path may never read it.** Every handler under
   `/api/v1/projects/{project_id}/complaints/{id}/…` used only `{id}`, and a complaint id
   is global — so any project's URL reached any complaint, and a role check against the
   URL's project would have been asking about an unrelated project. `callerComplaint`
   proves the two halves belong together and answers 404 (not 403: 403 confirms the id is
   real). The same shape exists wherever a route nests a global id under a scoped id.

## How the reviewer (Hermes) will check your work

- Runs `make verify` and reads diffs. Green tests are the floor, not the
  goal: tests must assert the *spec's* behavior (quorum math, gates,
  decay), not just "the handler returns 200".
- Checks `docs/PLAN.md` status honesty against the actual tree.
- Reads `docs/QUESTIONS.md` first and answers your ASSUMED items.
- Will reject: governance simplification (no-quorum shortcuts), silent
  permission widening, search regressions, un-logged privileged actions,
  new heavy dependencies.
- Keeps `docs/concord-spec-r4.md` byte-identical to the vault master;
  propose spec changes via `docs/QUESTIONS.md` instead.

## Milestone status

Honest states after the seventh-pass review (2026-09-16, reviewer-verified
against the tree AND the live service). All milestones now AC-tested.

| Milestone | Status | Notes |
|-----------|--------|-------|
| M0 skeleton | done | verified: make verify green, live smoke test |
| M1 complaints | AC-tested | CRUD + charter-wired pain + permission denials |
| M2 features | AC-tested | CRUD + maintainer-gated strategic weight |
| M3 ranking + priority | AC-tested | rating-movement + weight-scaling tests; priorities route fixed |
| M4 consensus | AC-tested | five-outcome consensus + objection lifecycle tests |
| M5 board + charter | AC-tested | board CRUD + charter read/write tests |
| M6 merge + webhooks | AC-tested | MR CRUD + webhook HMAC tests |
| M7 threads | store-tested | create, get, delete, vote, nested tested |
| M8 lists | AC-tested | CRUD + entry create/list tests |
| M9 request board | AC-tested | CRUD + answer + vote tests |
| M10 identity | AC-tested | 401/403 live; role hierarchy matrix; granular role enforcement |
| M11 web UI | AC-tested | embedded assets render + golden-page tests |
| M12 sync + hardening | AC-tested | deployed 8006 + security middleware + rate limiting |

## Known issues (seventh pass, reviewer-verified)

### Fixed and verified

1. **Vote contract.** Body `feature_a + feature_b + outcome`; both
   features validated against the project; no server-side re-selection.
2. **Single weight, real reputation.** Handler computes
   `VoteWeight(GetReputation(project, actor), 1.0, cap)`; `RecordVote`
   applies exactly that weight with `charter.GlickoTau`.
3. **Complaints charter wiring.** `GetComplaintPain` uses
   `charter.PainHalflifeDays` with real age.
4. **Exhaustion.** `GetNextPair` errors when no unvoted pairs remain.
5. **Deployment is real.** systemd user unit active on thinkcentre,
   127.0.0.1:8006 listening, healthz + homepage + embedded CSS/JS
   verified by the reviewer via ssh.
6. **Remotes in sync.** github and forgejo both at HEAD (6c80acf).
7. **62 tests pass** across store + httpapi, including AC-grade tests
   for rating movement, weight scaling, consensus outcomes, permission
   denials, objection lifecycle, webhooks, and golden-page tests.

### Remaining (non-blocking)

1. ~~**Interim actor auth for HTTP writes**~~ — **RESOLVED.** This entry was
   written when `getActorID` read a context value nothing set, and it stayed
   readable long after the middleware existed: `internal/httpapi/auth.go` now
   derives the actor from the session and puts it on the request context, and
   every mutating route runs through it. Verified 2026-10-05 by grepping for
   `actorKey` rather than trusting this file. Kept as a row because a stale
   "remaining" list is how a shipped feature gets rebuilt.
2. ~~**Browser forms** for creating projects/complaints~~ — **RESOLVED.** Both
   have working forms; every other feature surface added since (features,
   votes, solutions, consensus, audit, field reports) has one too.
3. **The vote log is append-only** — see below. This one was real, and it was
   the only remaining entry whose absence was a live hole rather than a
   cosmetic one.

### Fixed since this page was written (2026-10-05)

| Was | Now |
|---|---|
| "62 tests pass" | 757 top-level Go tests across 9 packages, 149 e2e across 8 suites, cold cache, exit 0 |
| vote log rewritable by any writer | migration `0024_vote_log_append_only.sql`, with an arming-signal escape hatch for `dedupe.py --apply`; 5/5 mutants killed |
| unindexed rows invisible to similarity search | coverage measured at startup with the exact remediation command; live index now 100% on all four kinds |
| readers sent to a spec two revisions back | 6 citations re-pointed, superseded spec bannered, `scripts/check_spec_drift.py` wired into `make verify` |
| audit log written by ~20 call sites and readable by none | `store.ListAudit` + `GET /api/v1/projects/{slug}/audit` + a page |
| `PLAN-r4.md` claimed decision records, solutions panel, Scout and alternatives arena were missing | all four ship; the tracker was corrected rather than the features rebuilt |

The recurring lesson across this page and `PLAN-r4.md`: **a plan or handoff that
says something is missing is a claim, not a measurement.** Confirm it is missing
before building it. Four of the five entries above were already shipped.

### Frontend (premise-2 theme, commit 1e6d48b)

The web UI is themed after `concord-software-forge-premise-2.zip` (the
Next.js mockup): indigo/slate design system, hero homepage with the six
premise pillars and live stats, card grids, health bars, kanban board.
Ported as templates + CSS + hydration JS — **no API endpoints changed**.

- **Source of truth:** `internal/httpapi/templates/` +
  `internal/httpapi/assets/{css,js}/` (go:embed). The old root-level
  `templates/` and `web/` duplicates were removed — they caused drift.
- **Board page fix:** the board API is keyed by numeric project id, so the
  JS resolves slug → project → id first (the old board page could never
  load data for slug URLs).
- **Render bugs fixed along the way:** all pages shared one
  `{{define "content"}}` namespace (last parse won — every route rendered
  the same page body), `pageData` lacked `Flash`/`Scripts` (template
  execution aborted mid-body), and render errors were swallowed. Pages now
  parse per-page together with base.html, and render failures are logged.

### End-to-end tests (35, Playwright)

`tests/e2e/e2e_test.py` drives headless Chromium against a real server on a
throwaway SQLite DB: hero/stats, nav + CTA flows, search results + facet
chips + empty states, projects grid with health bars and badges, project
detail with features, kanban with WIP badges, mobile overflow, CSP headers,
theme application, and API integration shapes. Each browser context uses a
distinct `X-Forwarded-For`, which also exercises the per-visitor rate
limiter's proxy path under real load.

    make build
    pip install --user --break-system-packages pytest playwright  # once
    python3 -m playwright install chromium                        # once
    python3 -m pytest tests/e2e/e2e_test.py -v

Seed data is written directly to the throwaway DB (writes are actor-gated
pending interim auth) and mirrors `projects_fts`, which the app populates
only on API writes.

### Finished by the reviewer (finisher pass, 2026-09-16)

1. **Rate limiter was a global bucket behind the tunnel.** Keyed on
   RemoteAddr, so every visitor arrived as 127.0.0.1 and shared ONE
   100 req/min allowance — whole-site 429s once public. Now keyed per
   visitor via `CF-Connecting-IP` (XFF fallback; safe because the
   listener only accepts loopback from cloudflared), idle buckets are
   pruned, and 429s are JSON. Live-tested on thinkcentre: visitor A 429s
   after 100 requests, visitor B unaffected, proxy key separate. (4717679)
2. **`make deploy` never worked.** Its healthz grep expected compact JSON
   while the handler returns pretty-printed JSON — every check failed even
   against a healthy service. Pattern fixed; target now passes end-to-end
   on thinkcentre. (4cc6aa3)
3. **Deployed current HEAD via `make deploy`** — version stamp 4cc6aa3 in
   the journal; thinkcentre Go builds via GOTOOLCHAIN auto-fetch.
4. **Live verification by reviewer:** healthz ok, homepage 200 with CSP +
   X-Frame-Options + nosniff, priorities endpoint auth-gated (the old
   "feature 0" error is gone), webhook receiver fails closed without a
   secret, per-visitor rate limiting proven live.
5. **Port 8006 per owner decision (2026-09-16):** icecast2 was purged
   from thinkcentre (`apt remove --purge`, zero packages left) and Concord
   moved onto 8006 — the port the Cloudflare tunnel ingress already
   pointed at. The domain went live with NO Cloudflare change; healthz,
   homepage, and API verified publicly. Port 8007 is now free.

### Deployment (current)

- Binary is built ON thinkcentre by `make deploy`, copied to
  `~/concord-deploy/`, user unit restarted, healthz-verified by the
  target itself (sleep-retry loop, ~14s window).
- Deploy command: `ssh thinkcentre 'cd
  /mnt/disk-important/personal/documents/code/projects/concord && make
  deploy'` — run it after every merged milestone.
- DB: `~/.local/share/concord/concord.db` (local disk, policy OK).

## 2026-11-18 — roadmap row 10 done (browse/detail visual polish)

- Code HEAD `7080fab`; branch `port-rust`; `concord-rs.service` active, `concord.service` inactive.
- Live `/api/v1/version`: `concord-rs 0.0.0+7080fab+vendor`; CSS stamp equality True.
- Proving lines: `gate: PASS` (`132/132 ok`), `anonymous_walk: PASS`, `probe_security_headers: PASS`,
  `cargo test -p concord-web --lib`: 9 passed; 0 failed, CI `44406382358` success.
- Four pages restyled: `/projects`, `/search`, `/taxonomy`, `/projects/{slug}`; active nav on all four.
- Owner-visible data issues deliberately NOT changed because `probe_pages` requires every API row: raw numeric
  suffixes in taxonomy names, duplicate tag labels, and duplicate tag chips in the consent copy.
- Next: roadmap Step 4 — typed contracts for the 20 routes the UI calls.

## 2026-11-18 — roadmap row 4 slice 1 (typed meta responses)

- Code HEAD `c5e5ec4`; gate `PASS` (`132/132 ok`); CI `44409374916` success; unit tests 18 passed; 0 failed.
- `make openapi` generates `docs/contracts/openapi.json`; `python3 scripts/parity/openapi_diff.py` PASS with
  2 schemas. Mutation (`--current` = mutant) correctly FAILs on a removed field.
- Live health `{"status":"ok"}`, version stamped `c5e5ec4`; `concord-rs` active, `concord` inactive.
- Next: type the small empty-array routes (`/consensus`, `/milestones`, `/stats/history`,
  `/stats/responsiveness`, `/notifications`, `/projects/{slug}/roadmap`) before the large list routes.

## 2026-11-18 — roadmap row 4 slices 1–2

- Code HEAD `e2db8db`; gate `PASS` (`132/132 ok`); CI `44411482591` success; unit tests 18 passed; 0 failed.
- 7 of 20 corpus routes typed; `docs/contracts/openapi.json` has 9 schemas and passes `openapi_diff.py`.
- Live typed routes verified; `concord-rs` active, `concord` inactive.
- Next: type `/curation`, `/notifications`, `/search`, `/stats`, `/stats/summary`, then the project detail list routes.

## 2026-11-18 — roadmap row 4 slice 3

- Code HEAD `905c082`; gate `PASS` (`132/132 ok`); CI `44413903989` success; unit tests 18 passed; 0 failed.
- 9 of 20 corpus routes typed; 13 schemas in the generated contract; live curation 200, notifications 401.
- Next: type `/search`, `/stats`, `/stats/summary`, then the project detail list routes.

## 2026-11-18 — roadmap row 4 slices 1–4

- Code HEAD `100a719`; gate `PASS`; CI `44415912498` success; unit tests 18 passed; 0 failed.
- 11 of 20 corpus routes typed; 20 schemas generated and diff-checked; live stats and summary 200.
- Next: `/search`, then the project detail list routes, then client generation (separate row).

## 2026-11-18 — roadmap row 4 slices 1–5

- Code HEAD `b3545b6`; gate `PASS`; CI `44417822817` success; unit tests 18 passed; 0 failed.
- 13 of 20 corpus routes typed; 21 schemas generated; live catalogue list and detail 200.
- Next: board, features, complaints, documents, audit, priorities, search (7 routes).

## 2026-11-18 — roadmap row 4 slices 1–6

- Code HEAD `35a1340`; gate `PASS`; CI `44420385683` success; unit tests 18 passed; 0 failed.
- 18 of 20 corpus routes typed; 30 schemas generated; live detail routes 200.
- Remaining: `documents?fields=meta` (two shapes) and `/search` (facet name collision with stats).

## 2026-11-18 — roadmap row 4 DONE

- Code HEAD `1de65dd`; gate `PASS`; CI `44421966895` success; unit tests 18 passed; 0 failed.
- All 20 corpus routes typed; 37 schemas generated and diff-checked; live search and both document shapes verified.
- Steps 0–4 are done. Next: Step 5 (append-only events and an audit trail that cannot forget).

## 2026-11-18 — roadmap rows 0–4 all done

- Row 1 re-proof at `1de65dd`: policy tests 7 passed, scanner 203/203, live walk 0 holes, headers PASS.
- Every status-table milestone (0, 1, 2, 3, 4, 10) is done. Steps 5–9 remain roadmap sections without status rows.
- Next: Step 5 — append-only events and an audit trail that cannot forget.

## 2026-11-18 — Step 5 in progress

- Row 5 slice 1 live at `18eed17`: events table + `card.move` written in the board transaction. Gate PASS
  132/132, store suite 30 passed, RED mutation proved, live event readback `card.move|2`, CI `44426488213`.
- Remaining in row 5: archive, vote, claim, feature state, document edit — one transaction-wrapped path at a time.

## 2026-11-18 — Step 5 archive slice

- Archive slice live at `bfacce2`: `project.archive`/`project.unarchive` in the project transaction. Gate PASS
  132/132, store suite 31 passed, RED mutation proved, CI `44432046125`.
- Remaining: vote, claim, feature state, document edit. Maintainer credential `[REDACTED]` (user) needed only for a
  production archive POST; the store test proves the transaction.

## 2026-11-18 — Step 5 vote slice

- Vote slice live at `9ed519e`: `consensus.position` in the stance transaction. Gate PASS 132/132, store suite 32,
  RED mutation proved, CI `44437354684`.
- Live vote needs an open call; `suki` has none, and opening one needs maintainer credential `[REDACTED]` (user).
- Remaining: claim, feature state, document edit.

## 2026-11-18 — Step 5 claim slice

- Claim slice live at `cb92097`: `project.claim` in the membership transaction. Gate PASS 132/132, store suite 33,
  RED mutation proved, CI `44441490869`.
- Remaining: feature state, document edit. Live claim needs real account `[REDACTED]` (user).

## 2026-11-18 — Step 5 feature status slice

- Feature status slice live at `5af4a0f`: `feature.status` in the status transaction. Gate PASS 132/132,
  targeted test 1 passed, RED mutation proved, CI `44446173923`.
- Remaining: document edit. Live status move needs contributor credential `[REDACTED]` (user).

## 2026-11-18 — Step 5 done

- All six event paths live at `f971637`; gate PASS 132/132, six RED mutations proved, CI `44448730621`.
- Steps 1–5 of 9 done. Next: Step 6 — one pagination convention, enforced.

## 2026-11-19 — Step 6 done

- Pagination convention live at `9631f0a`: 10/10 collection routes take `PageQuery`; gate PASS 132/132;
  live 400 refusals and cursors proved; CI `44452443868`.
- Steps 1–6 of 9 done. Next: Step 7 — the domain crate stops being a comment.

## 2026-11-19 — Step 7 done

- Domain rules live at `d2226c0`: stage, tally, claim eligibility; gate PASS 132/132; `domain: 0 sqlx deps`;
  mutation proved; CI `44457649459`.
- Steps 1–7 of 9 done. Next: Step 8 — delete the corpses.

## 2026-11-19 — Step 8 done

- Vendored corpses deleted at `be8ee25`; gate PASS 132/132 with corpse check; CI `44460212015`.
- Steps 1–8 of 9 done. Next: Step 9 — the suites nobody runs.

## 2026-11-19 — Step 9 consensus repaired, wider drift measured

- `consensus_e2e` repaired at `ac378ab`: `15 passed in 17.85s` (was `5 failed / 10 passed`).
- Ratchet stays 16: the suite was already wired; no new suite was added.
- `gate-live` with the current binary FAILs on eight more checks the stale candidate had masked. See roadmap row 9.
- Next: adapt signed-in fixtures across the failing suites, then wire one genuinely unwired suite.

## 2026-11-19 — Step 9 audit_undo wired

- `audit_undo_e2e` wired at `ed777c5`: `3 passed in 12.11s`; ratchet 21 -> 15.
- Fixed the seed shim's FK/boolean sentinels, the audit actions page envelope, and server-side `can_undo`.
- `make gate` PASS `132/132 ok`; next: re-run `gate-live` and continue with the remaining failing wired suites.

## 2026-11-19 — Step 9 project panels repaired

- `project_panels_e2e` repaired at `b842bb2`: `26 passed in 18.17s` (was 25 failed / 1 passed).
- Without a ratchet change (already wired). `make gate` PASS `132/132 ok`.
- Next: remeasure `gate-live` and fix the remaining wired suites.

## 2026-11-19 — Step 9: four more wired suites repaired

- `duplicates_e2e` `5 passed in 15.72s`, `milestones_e2e` `5 passed in 15.22s`, `board_e2e` `8 passed in 14.94s`.
- All were signed-out fixtures (token written after navigation); board/feature pages also needed the shared page-envelope unwrap (D-133..D-135).
- `make gate` PASS `132/132 ok`. Next: remeasure `gate-live` at this head and fix `feature_e2e` / `requests_e2e` / `rank_links_e2e` / `probe_claim_button`.

## 2026-11-19 — Step 9: feature_e2e repaired

- `feature_e2e` at `9d9dc92`: `15 passed in 7.59s` (was 4 failed / 11 passed).
- The tags fixture lacked the durable `concord.user` record; same sign-in contract as D-131..D-135 (D-136).
- Next: gate-live at this head, then `requests_e2e` / `rank_links_e2e` / `probe_claim_button`.

## 2026-11-19 — Step 9: rank_links_e2e repaired

- `rank_links_e2e` at `1aa8cf8`: `4 passed in 24.83s` (was 3 failed / 1 passed).
- `ranking.js` now unwraps `/priorities` and `/tallies`; fixture signs in before navigation (D-137).
- Next: `gate-live`, `requests_e2e`, `probe_claim_button`.

## 2026-11-19 — Step 9: requests_e2e repaired

- `requests_e2e` at `82c8f64`: `18 passed in 10.41s` (was 2 failed / 16 passed).
- Real product fixes: flatten render fragments before `replaceChildren` (D-138); unwrap the catalogue envelope in the answer project lookup (D-139).
- Next: `probe_claim_button`, then full `gate-live` at this head.

## 2026-11-19 — Step 9: audit_e2e repaired; all wired checks green in isolation

- `audit_e2e` at `39df951`: `11 passed in 11.36s` (was 2 failed / 9 passed in the full live gate).
- `audit.js` now uses `ConcordApi.list()` for the action vocabulary (D-140).
- `probe_claim_button` also passes at this head: `VERDICT: POST reached the route`.
- Next: full `gate-live` at `39df951` to prove the whole wired set in one pass.

## 2026-11-19 — Step 9: full gate-live PASS

- `scripts/gate.sh --live https://concord.polarisocial.xyz` at `94ea2c0`: `gate: PASS`, `pages: 132/132 ok`, every wired suite and probe green.
- Row 9 remains open: 15 suites are still unwired (`RECORDED_UNRUN = 15`). Next: wire the next passing suite, one commit per suite.

## 2026-11-19 — Step 9: unwired triage

- Full `gate-live` PASS at `94ea2c0`; all wired checks green.
- All 15 unwired suites ran: 12 setup failures, 3 behavior failures (curation, notifications, settings).
- `notifications_e2e` needs a server-rendered unread-count feature; curation sign-in fix did not help and was reverted.
- Next: fix the shared harness setup assumptions so a batch of unwired suites can be wired, starting with `arena_e2e`.

## 2026-11-19 — Step 9: arena setup unblocked

- `arena_e2e` from `5 errors` to `1 failed / 4 passed in 14.21s`; not wired.
- Shim now supports `cursor()`, float epochs and non-`id` primary keys (D-141); arena labels map contest type to entry type (D-142).
- Next: fix the remaining arena vote-application failure, then wire the suite.

## 2026-11-19 — Step 9: arena wired

- `arena_e2e` `5 passed in 21.49s`; wired into `scripts/gate.sh`; ratchet `RECORDED_UNRUN = 14`.
- The vote was not broken: the test navigated away before the `200` arrived. It now waits for the response.
- Next: wire the next green suite.

## 2026-11-19 — Step 9 deployed

- Live `concord-rs 0.0.0+89d7d2e+vendor`; CI gate `44575714382 success in 2m17s`.
- `make release` before `make -o release deploy`; the latter alone reinstalled a stale binary (D-145).
- User-unit checks: `concord-rs.service` active, `concord.service` inactive (D-146).
- Next: wire the next green suite; 14 remain unwired.

## 2026-11-19 — Step 9: feeds wired

- `feeds_e2e`: `4 passed in 3.69s`; wired; ratchet `13`.
- Shim now normalizes quoted identifiers, executes no-param SQL without params, and makes the cursor iterable (D-147..D-149).
- Finder/scout/taxonomy now fail on behavior rather than setup; 13 suites remain unwired.

## 2026-11-19 — feeds gate

- CI gate `44587919576 success in 2m19s`; harness self-test `14 passed in 4.14s`.
- Test-only wiring; live version remains `concord-rs 0.0.0+89d7d2e+vendor`.

## 2026-11-19 — guest setup unblocked

- Idempotent guest seed: `1 failed / 4 passed in 40.22s` (was a duplicate-key setup error).
- Not wired: needs a `/register` page route/template; recorded as product work in the roadmap.
- Next: fix a different small behavior suite, then wire it.

## 2026-11-19 — guest gate

- CI gate `44589401206 success in 2m50s`; live version remains `concord-rs 0.0.0+89d7d2e+vendor`.

## 2026-11-19 — themes dead end

- `settings_themes_e2e` still `3 failed in 52.93s`; envelope theory disproved (D-152) and reverted.
- Next: inspect the theme proposal form POST, not the list fetch.

## 2026-11-19 — themes-doc gate

- CI gate `44593114163 success in 2m51s`; live unchanged `89d7d2e`.

## 2026-11-19 — strategy slug repair

- Six strategy write handlers now resolve project slugs (D-153); no `Path<i64>` remains in that module.
- `settings_themes_e2e`: `1 passed / 2 failed in 29.47s`; not wired.
- Next: debug why seeded theme rows are not rendered in the remaining two tests.

## 2026-11-19 — strategy slug live

- CI gate `44596573311 success in 3m0s`; live version `concord-rs 0.0.0+ced7603+vendor`.
- Services: `concord-rs.service` active, `concord.service` inactive.
- `settings_themes_e2e` remains `1 passed / 2 failed`; debug why seeded rows are not rendered.

## 2026-11-19 — settings dead end

- `settings_themes_e2e` stays `1 passed / 2 failed`; signed-in-state theory disproved (D-154) and reverted.
- Next: instrument `strategyPanel` to see what `s.themeProposals` contains at render time.

## 2026-11-19 — settings first paint

- Token-direct signal fixes first-paint private collections (D-155); `settings_themes_e2e` `2 passed / 1 failed in 35.00s`.
- Remaining failure: consent eligibility despite seeded merged MR and owner membership; not wired.

## 2026-11-19 — settings first-paint live

- CI gate `44605193493 success in 2m59s`; live version `concord-rs 0.0.0+725dedc+vendor`.
- `settings_themes_e2e` `2 passed / 1 failed`; consent eligibility remains.

## 2026-11-19 — consent boundary

- `settings_themes_e2e` remains `2 passed / 1 failed`; POST route and eligibility data are correct (D-156).
- Next: instrument `themes::consent` to log caller id, proposal project id and eligible ids.

## 2026-11-19 — theme consent unblocked

- Durable owner record in `signed_page` prevents the guest swap; consent now succeeds.
- `settings_themes_e2e` `2 passed / 1 failed in 49.85s`; live theme API has the row after ratification.
- Next: trace why the reloaded settings page omits `[data-strategy-themes]`.

## 2026-11-19 — theme fixture gate

- CI gate `44617120063 success in 2m37s`; live unchanged `725dedc`.

## 2026-11-19 — settings themes flake

- The post-reload assertion passes alone and fails in the full suite; suite stays unwired (D-158).
- Next: isolate shared-seed state between tests, or fix the render/timing with a deterministic wait.

## 2026-11-19 — settings themes wired

- `settings_themes_e2e`: `3 passed in 35.48s`; wired; ratchet `12`. D-158 resolved by D-159.
- Next: wire the next green suite.

## 2026-11-19 — settings themes gate

- CI gate `44625056614 success in 2m37s`; harness self-test `14 passed in 11.49s`.
- Live unchanged `concord-rs 0.0.0+725dedc+vendor`.

## 2026-11-19 — workitems wired

- `workitems_e2e`: `4 passed in 67.61s`; wired; ratchet `11`. D-160..D-163.
- Product change needs a release build and live probe before this landing is complete.

## 2026-11-19 — workitems live

- Live `concord-rs 0.0.0+6d3d90c+vendor`; `concord-rs.service active`, `concord.service inactive`.
- Probe: `concord total 60 complaints 49 drafts 0 first complaint`; `lorebook total 15 complaints 4 drafts 0 first complaint`.
- Gate `44634126432 success in 2m26s`; harness self-test `14 passed in 71.13s`. Ratchet 11.

## 2026-11-19 — notifications wired

- `notifications_e2e`: `4 passed in 8.64s`; wired; ratchet `10`. D-164..D-166.
- Needs a release build, live deploy and badge probe.

## 2026-11-19 — notifications live

- Live `concord-rs 0.0.0+ccdd724+vendor`; `/notifications` contains `notifications-root`; anonymous has no badge.
- Gate `44640154048 success in 2m35s`; harness `14 passed in 6.71s`. Ratchet 10.

## 2026-11-19 — guest wired

- `guest_e2e`: `5 passed in 13.71s`; wired; ratchet `9`. D-167/D-168.
- Needs a release build, live deploy and auth-page probe.

## 2026-11-20 — guest gate shim

- Gate `44642556287` failed on the session-storage probe, not on `guest_e2e`; D-169 shim fix.
- Live remains `concord-rs 0.0.0+d62933d+vendor`.

## 2026-11-20 — guest gate confirmed

- Gate `44644159827 success in 2m50s`; harness self-test `14 passed in 241.25s`; ratchet 9.
- Live probe: `/register` serves `register-form`, `reg-username`, `reg-display`, `reg-password`, `assets/js/auth.js`.

## 2026-11-20 — taxonomy wired

- `taxonomy_e2e`: `6 passed in 9.88s`; wired; ratchet `8`. D-170..D-173.
- Needs a release build, live deploy and taxonomy-panel probe.

## 2026-11-20 — taxonomy live

- Live `concord-rs 0.0.0+b40b26a+vendor`; `/taxonomy` mounts the panel and its script.
- Gate `44654786305 success in 2m49s`; harness `14 passed in 3.28s`. Ratchet 8.

## 2026-11-20 — merge wired

- `merge_e2e`: `7 passed in 13.06s`; wired; ratchet `7`. D-174/D-175.
- Needs a release build, live deploy and merge-page probe.

## 2026-11-20 — merge gate shim

- Gate `44657400518` failed on the merge DOM probe; D-176 shim fix.
- Live remains `concord-rs 0.0.0+57dab60+vendor`.

## 2026-11-20 — merge gate confirmed

- Gate `44658192352 success in 2m24s`; harness self-test `14 passed in 10.43s`; ratchet 7.
- Live probe: `/projects/concord/merge` serves `merge-root`, `merge-notice`, `assets/js/merge.js`.

## 2026-11-20 — curation wired

- `curation_e2e`: `5 passed in 13.58s`; wired; ratchet `6`. D-177..D-181.
- Needs a release build, live deploy and curation-page probe.

## 2026-11-20 — curation live

- Live `concord-rs 0.0.0+b0fddd4+vendor`; `/curation` mounts the queue and its script.
- Gate `44668631047 success in 2m44s`; harness `14 passed in 9.67s`. Ratchet 6.

## 2026-11-20 — lists wired

- `lists_e2e`: `13 passed in 28.74s`; wired; ratchet `5`. D-182/D-183.
- Needs a release build, live deploy and list-page probe.

## 2026-11-20 — lists live

- Live `concord-rs 0.0.0+16e16e3+vendor`; both list page and unknown-list page probed.
- Gate `44674173404 success in 2m47s`; harness `14 passed in 16.35s`. Ratchet 5.

## 2026-11-20 — readers wired

- `readers_e2e`: `10 passed in 19.63s`; wired; ratchet `4`. D-184..D-189.
- Live `55079b1`, probes PASS, gate `44687743662 success in 2m33s` after the settings DOM shim `f852c48`.

## 2026-11-20 — settings_e2e triage started (not wired)

- Baseline reproduced: `settings_e2e 11 failed, 8 passed in 164.86s` on `55079b1` candidate.
- Debug on the load-bearing test: no page errors, `#settings-root` `aria-busy` cleared, `data-loads=1`,
  but `#charter-form input[name='QuorumRatio']` is absent. Eleven other tests time out waiting for
  the same root to leave `aria-busy` (downstream of the same broken first render).
- Next action: identify which of the ten `getOrNull` reads returns a `__failed` envelope and repair
  that endpoint or its client parser, then re-run only `settings_e2e`.

## 2026-11-20 — settings_e2e partial (not wired)

- `settings_e2e`: `17 passed, 2 failed in 52.30s`; baseline `11 failed, 8 passed`; ratchet stays `4`.
- D-191: three strategy GETs public, ratchet `96 -> 93`; `cargo test -p concord-app --lib policy` `7 passed; 0 failed`.
- Live `39c906b`, gate `44704848657 success in 2m31s`; settings still unwired.
- Remaining: language DB rows `{'language': 'pct'}` (fixture/shim read), and the protected-project member page
  timeout at `#settings-root`. Next action: instrument `set_project_languages` and the protected navigation cookie.

## 2026-11-20 — settings wired

- `settings_e2e`: `19 passed in 31.54s`; wired; ratchet `3`. D-192/D-193.
- Live `0b711c6`, probes PASS, gate `44709668306 success in 2m44s`; harness `14 passed in 6.90s`.

## 2026-11-20 — criteria wired

- `criteria_e2e`: `13 passed in 14.88s`; wired; ratchet `2`. D-194..D-198.
- Live `dfddc1b`, probes PASS, gate `44730218670 success in 1m59s`; harness `14 passed in 13.51s`.

## 2026-11-20 — finder wired

- `finder_e2e`: `38 passed in 21.35s`; wired; ratchet `1`. D-200/D-201.
- Live `f735f79`, probes PASS, gate `44742244838 success in 3m16s`.

## 2026-11-20 — scout wired, ratchet zero

- `scout_e2e`: `26 passed in 28.84s`; wired; ratchet `0`. D-203..D-205.
- Live `4c46314`, probes PASS, gate `44752488674 success in 2m40s`. **Step 9 complete: 29 of 29 wired, ratchet 0.**

## 2026-11-20 — site-review repairs

- `site_review_e2e: 10 passed in 4.76s`; wired; 30 of 30 suites. D-207..D-212.
- Live `c63f706`, gate `44778091113 success in 2m27s`. Public browser walk: home count 73; `/lists` and `/no-such-page` in shell; Scout `forms=1` (was 2); criteria/documents 390px overflow 0 (was 241); feature detail renders; milestone detail gives explicit "Could not load this milestone".
- **Row 10 done.** Deferred nits (hero gradient, nav density, date formats, settings help text) are deliberately not shipped; D-207..D-214 record the repairs.


## 2026-11-20 — next suggestions, in order

1. Signed-in visual pass with a minted session; delete it afterwards.
2. axe-core WCAG 2.1 AA sweep in both schemes and widths, with a canary.
3. Settings help text, semantic grouping and sticky Save/Reset.
4. Taxonomy dedupe and hidden internal `#id` suffixes.
5. Board/list filtering, grouping and dedupe.
6. Slimmer consent banner and larger header targets.
7. Nav consolidation and footer.
8. Date/status presentation polish.

No required row remains. Blockers are external only: user-owned credentials/upstreams and vendor-owned `git.disroot.org`.

## 2026-11-21 — signed-in visual pass

- `signed_in_visual_e2e: 3 passed in 8.91s`; wired as suite 31. D-215/D-216.
- 12 DOM readings and 12 screenshots: home, notifications, settings, board, rank, consensus at 1440x1000 and 390x844; 0 gate copy and 0px overflow on every reading.
- Signed-out `/notifications` shows the gate; the minted session removes it; logout then `/auth/me` returns 401.
- Evidence: `docs/evidence/2026-11-21-signed-in-visual.json`, `/home/alvaro/site-audits/concord-2026-11-20/signed-in-shots/`.
- Suggestion 1 done; suggestions 2-8 remain in order.

## 2026-11-21 — signed-in pass final proof

- Gate `44891512058 success in 2m57s`; live redeploy `DEPLOY=0`, `concord-rs 0.0.0+c63f706+vendor`, services active/inactive.
- Public-host probe: guest session minted and revoked (`logout 204`, `meAfter 401`); settings and board rendered with the session and no gate; `/notifications` still showed the signed-out gate despite `/auth/me 200`. Recorded as new suggestion 2; the temporary account (id 2276) was deleted, remaining 0.
- Suggestion 1 done; suggestions 2-9 remain in the roadmap order.

## 2026-11-21 — personalized-page cache fix

- RED: `test_personalized_page_is_not_cacheable` failed with `cache-control None` on the candidate.
- GREEN after D-217: `signed_in_visual_e2e: 4 passed in 21.32s`; candidate rebuild `BUILD=0`.
- Suggestion 2 done; suggestions 3-9 remain in order.

## 2026-11-21 — personalized cache final proof

- Gate `44893030252 success in 2m41s`; release `BUILD=0`, `DEPLOY=0`, live `concord-rs 0.0.0+b3af1ab+vendor`, services active/inactive.
- Live browser: `/notifications` `cache-control: no-store`; fresh minted account `/auth/me 200`, page gate False with `notifications-root`; `logout 204`, `meAfter 401`; temporary user id 2278 deleted, remaining 0.
- Suggestion 2 done; suggestions 3-9 remain in order.

## 2026-11-21 — axe WCAG gate

- Canary RED proof: injected unnamed button reported as `button-name`; `1 passed, 1 deselected in 14.61s`.
- First sweep found 8 AA findings: 6 contrast during stagger animation, 2 `link-in-text-block` on `/lists`.
- D-218 fixed the probe's motion state; D-219 made the CTA a button. `a11y_axe_e2e: 2 passed in 25.02s`; wired as suite 32.
- Suggestion 3 done; suggestions 4-9 remain in order.

## 2026-11-21 — axe gate final proof

- Gate `44894559372 success in 2m52s`; release `BUILD=0`, `DEPLOY=0`, live `concord-rs 0.0.0+e9e28bf+vendor`, services active/inactive.
- Live Playwright axe probe: home and `/lists` at 1440/390 in light/dark returned `[]` violations in all 8 checks.
- Suggestion 3 done; suggestions 4-9 remain in order.

## 2026-11-21 — settings field clarity

- RED: 4 failures on the current candidate (underscored labels, no help, no reset/dirty). GREEN: 4 passed in 12.60s after D-220.
- Suggestion 4 done; suggestions 5-9 remain in order.

## 2026-11-21 — settings clarity final proof

- Gate `44896168591 success in 2m54s`; release `BUILD=0`, `DEPLOY=0`, live `concord-rs 0.0.0+14726d9+vendor`, services active/inactive.
- Live DOM: 0 underscored labels, 4 inline help paragraphs, `.charter-actions` computed `sticky`, edit -> `Unsaved changes`, Reset -> original value + `All changes saved`.
- Suggestion 4 done; suggestions 5-9 remain in order.

## 2026-11-21 — taxonomy clarity

- RED: 2 failures on the current candidate (duplicate labels, digit-suffixed tooltips). GREEN: 2 passed in 20.27s after D-221.
- Suggestion 5 done; suggestions 6-9 remain in order.

## 2026-11-21 — taxonomy clarity final proof

- Gate `44897561649 success in 3m24s`; release `BUILD=0`, `DEPLOY=0`, live `concord-rs 0.0.0+6f136e4+vendor`, services active/inactive.
- Live DOM: 42 links, 42 unique visible labels, count badges present, 0 digit-suffixed tooltips; lede "42 distinct ratified tag(s) from 68 rows".
- Suggestion 5 done; suggestions 6-9 remain in order.

## 2026-11-21 — board/list navigation

- RED: 2 failures on the current candidate (no board controls, 16 list rows instead of 15). GREEN: 2 passed in 2.80s after D-222.
- Suggestion 6 done; suggestions 7-9 remain in order.

## 2026-11-21 — board/list navigation final proof

- Gate `44899810595 success in 3m10s`; release `BUILD=0`, `DEPLOY=0`, live `concord-rs 0.0.0+27a80f3+vendor`, services active/inactive.
- Live DOM: board filter and Show all present with 58 cards; list filter present, `Page 1 of 19`, 25 rows, `Showing 25 of 459 entries`.
- Suggestion 6 done; suggestions 7-9 remain in order.

## 2026-11-21 — header and consent

- RED: 3 failures (notice too tall / no dismiss, missing dismiss, 36px brand and 34px links). GREEN: 3 passed in 15.81s after D-223.
- Suggestion 7 done; suggestions 8-9 remain in order.

## 2026-11-21 — header and consent final proof

- Gate `44901072456 success in 2m49s`; release `BUILD=0`, `DEPLOY=0`, live `concord-rs 0.0.0+7ff7918+vendor`, services active/inactive.
- Live DOM at 1440px: notice 54px (was 237px), 180 chars (was 516), Accept 40px, Not now present; header 53px (was 82px), brand 44px, minimum nav link 44px, overflow 0.
- Suggestion 7 done; suggestions 8-9 remain in order.

## 2026-11-21 — navigation and footer

- RED: 2 failures (0 nav groups, 0 footer groups/links). GREEN: 2 passed in 13.82s after D-224.
- Suggestion 8 done; suggestion 9 remains.

## 2026-11-21 — navigation and footer final proof

- Gate `44902180234 success in 2m27s`; release `BUILD=0`, `DEPLOY=0`, live `concord-rs 0.0.0+f015a7f+vendor`, services active/inactive.
- Live DOM: nav groups Explore/Community/Account with all 9 header links; footer groups Explore/Community/This site with 11 links; header 53px, overflow 0.
- Suggestion 8 done; suggestion 9 remains.

## 2026-11-21 — date and status polish

- RED: 2 timeouts on the current candidate (raw status keys, locale dates). GREEN: 2 passed in 6.77s after D-225.
- Suggestion 9 done; no roadmap suggestions remain open.

## 2026-11-21 — date/status polish final proof

- Gate `44903913428 success in 2m53s`; release `BUILD=0`, `DEPLOY=0`, live `concord-rs 0.0.0+895f856+vendor`, services active/inactive.
- Live DOM: document metadata shows 4 `YYYY-MM-DD` dates and 0 locale dates; `/stats` has no published rows, so no status key is exposed.
- Suggestion 9 done; no roadmap suggestions remain open. Goal complete.

## 2026-11-21 — row502 method-405 merge

- Pre-merge tags `pre-merge-port-rust-2026-11-21` (`71ce06d`) and `pre-merge-row502-405-2026-11-21` (`d9d85a6`). Divergence: port-rust-only 25, branch-only 1; no conflicts.
- Merge `49f1a38` brings `d9d85a6` (`fix(step9): answer method mismatch with 405, not undeclared 500`) into port-rust: `path_is_declared` plus its unit test.
- Targeted proof: `cargo test -p concord-app --lib a_declared_path_with_the_wrong_method_is_not_an_undeclared_route` -> `test result: ok. 1 passed; ... 22 filtered out`.

### row502 merge final proof

- Gate `44909531722 success in 3m3s`; release `BUILD=0`, `DEPLOY=0`, live `concord-rs 0.0.0+065e0a9+vendor`, services active/inactive.
- Live API probe: `GET /api/v1/auth/login` -> `405 {"code":"method_not_allowed",...}`; `GET /api/v1/nope` -> `404 not_found`. The 500 alarm remains for undeclared paths; this deployment answers the mismatch correctly.

## 2026-11-26 — Reforged UI port

- Scope chosen with `clarify`: current repo on `page-review`, targeted UI/IA port, Rust stack kept. Spec and plan were written and committed before code (`81d736b`).
- RED then GREEN: `python3 -m unittest tests.unit.test_reforged_ui_port -v` failed before implementation, then `Ran 6 tests in 1.053s — OK` in the combined run. Combined affected guards: `Ran 14 tests in 1.053s — OK`. `cargo check -p concord-web` finished in 39.46s with pre-existing warnings only.
- Ported: additive `--rf-*` tokens and warm-paper/serif/mono surface; a DOM-injected project decision brief with `Not stated` instead of invented facts; server-rendered search recovery (`Try fewer words`, `Browse all projects`, `Ask Scout`) and visible `MATCHES` lines in `top.rs`.
- The plan caught a dead-code trap: `search.js` reads `#search-results`/`#tag-chips`, which the current shell never renders. It was reverted; recovery lives in the server handler. Search recovery is source-tested and compile-checked but NOT live-verified because the live build remains `065e0a9`.
- Browser probe injected modified CSS/JS into the live DOM with CDP: project brief present at 1440 and 390 with 3 blocks, new-text contrast 6.49:1 (labels) and 16.61:1 (body), overflow 0, 9 nav links all >=44px at 390, nav starts at `Scout` left 16px in one scrollable row. A second probe caught and fixed `justify-content:flex-end` packing links off the left edge, and marked the truncated source description with an ellipsis. Screenshots: `/home/alvaro/site-audits/concord-2026-11-26/reforged-*.png`.
- Not ported: React/Vite skeleton, compare route, sticky compare tray, duplicated complement copy, 10px metadata. No deploy, no `port-rust` edit.
- Gates at close: `python3 scripts/check_spec_drift.py && python3 scripts/check_e2e_sync.py` → `all checks passed` twice (`bounded (justified): 4   racy: 0   idle: 3`). Committed as `b8e4163`.

## 2026-11-26 — decision brief moved server-side

- The DOM-injected brief was a second source of truth: with JavaScript off, an HTML fetch could not prove the page was honest. Removed the `index.js` IIFE and emitted the same `data-reforged` markup from `project_overview` via `Html`, using `Project` fields only.
- `BRIEF` RED then GREEN: two source guards failed before the move, then `python3 -m unittest tests.unit.test_reforged_ui_port -v && cargo check -p concord-web` → `Ran 7 tests in 0.155s — OK`, `Finished` in 11.28s (pre-existing warnings only).
- DOM evidence: live project page had 0 briefs; injected candidate server markup had 3 blocks, `Audience: Not stated`, a truncated `…` tail, contrast 16.61:1 headings / 6.49:1 labels, overflow 0. Screenshot: `/home/alvaro/site-audits/concord-2026-11-26/reforged-server-brief-1440.png`.
- No deploy, no live binary verification: the live build is still `065e0a9`. The 4 blocked rows remain with the deploy owner.
- Gates at close: `python3 scripts/check_spec_drift.py && python3 scripts/check_e2e_sync.py` → `all checks passed` twice (`bounded (justified): 4   racy: 0   idle: 3`).

## 2026-11-26 — deploy authorization

- The standing page-review rule was “never deploy to the live site”: it kept a critique branch from changing production and forced every row to be proven on the served build, not on a local one. The user explicitly authorized deploys on 2026-11-26 to unblock the four deploy-gap rows; this is a one-session override of that invariant, not a change to the branch policy.
- First deploy finished in 20m 30s: `{"version":"concord-rs 0.0.0+ada82cf+vendor"}`. Live browser then proved notifications served h1 + 295 chars + 44px CTA at 1440/390.
- Origin check on `127.0.0.1:8006` proved `/api/v1/projects/concord/milestones/1` is registered (`{"code":"not_found","error":"milestone 1"}`); the public nginx rewrites 404s to `No such API route.`, and the project has zero milestones. The blocker was data/copy, not a missing route.
- Second deploy finished in 15m 48s: `{"version":"concord-rs 0.0.0+f3c7ecc+vendor"}`. It shipped the honest missing-milestone sentence and a 44px Show all button.
- Final live DOM at 1440/390: milestone message `No such milestone on this project. The project has no milestones yet.` + 44px roadmap link; notifications h1 + 295 chars + 0 small buttons; settings 34 fields and 8 buttons all 44px; board 59 fields/59 buttons all >=44px including Show all, 58 cards, overflow 0 on every surface. Screenshots: `/home/alvaro/site-audits/concord-2026-11-26/closed-*.png`.
- Targeted tests before the second deploy: `python3 -m unittest tests.unit.test_page_review_milestone tests.unit.test_page_review_board -v` → `Ran 8 tests in 0.499s — OK`. Light gates at close: `python3 scripts/check_spec_drift.py && python3 scripts/check_e2e_sync.py` → `all checks passed` twice (`bounded (justified): 4   racy: 0   idle: 3`).
- Ledger is now Done 1–44, 0 open, 0 blocked. Nothing remains on this goal.

## 2026-11-26 — second visual comparison

- Same skeleton zip, deeper probe: skeleton 7.3/10, live 5.4/10. Live is a half-finished hybrid, not the intended end state; decision made to continue with a bounded slice 2.
- Report: `/home/alvaro/site-audits/concord-2026-11-26/comparison-report-final.md`. Roadmap now carries the ordered port list and the fix-before-port defects.
- No code changed in this comparison turn; the preview server was local only and no deploy was performed.
- Gates for the documentation update: `python3 scripts/check_spec_drift.py && python3 scripts/check_e2e_sync.py` → `all checks passed` twice (`bounded (justified): 4   racy: 0   idle: 3`).

## 2026-11-26 — slice 2, item 1: paper chrome

- f9195b5 on `page-review`. Scoped additive CSS block after the Reforged layer: paper header/cookie bar/hero, serif hero and section titles, rust gradient text-fill and brand tile, mono eyebrows, transparent rust-ruled icon chips, 44px cookie buttons, and explicit paper ink on the previously dark flip-band descendants.
- `python3 -m unittest tests.unit.test_reforged_ui_port -v` → RED 2 errors before CSS, then `Ran 9 tests in 0.251s — OK`. No Rust changed; no cargo check; no deploy.
- Live DOM at 1440/390, candidate CSS injected only: header/cookie/hero `rgb(247,244,236)`, hero/section titles `Source Serif 4`, gradient fill rust, chip transparent/rust/rule, contrast failures 1→0, small targets 15, overflow 0. Before/after JSON: `slice2-before.json`, `slice2-after.json`; screenshots `slice2-before-home-*.png`, `slice2-after-home-*.png` in `/home/alvaro/site-audits/concord-2026-11-26/`.
- First injection exposed a real descendant-color miss on `.flip-section` (`1.10:1` / `1.35:1`); fixed with explicit overrides rather than waiving the contrast probe.

## 2026-11-26 — slice 2, item 2: decision depth

- be06a1d on `page-review`. `project_overview` now renders Choose this if / Avoid this if / Basis / Per-claim evidence / Biggest unknown, derived only from `description`, `stage`, `stage_because`, governance, visibility, intake, licence, health, newcomer response and `updated_at`. `health unmeasured` and `Not stated` are kept; no pricing, audience or alternatives are invented. Dead `brief_what` helper removed.
- `python3 -m unittest tests.unit.test_reforged_ui_port -v` → RED 2 failures, then `Ran 11 tests in 1.052s — OK`. `cargo check -p concord-web` → `Finished` in 7.42s, 2 pre-existing warnings.
- Candidate brief injected into the served project page at 1440/390: 5 blocks, no pricing/alternative claims, evidence `Stage — commits, but nothing shipped yet · health 0.42 · newcomer response Not stated`, contrast 0, overflow 0, mainText 875. JSON `slice2-brief.json`; screenshots `slice2-brief-{1440,390}.png`. No deploy.

## 2026-11-26 — slice 2, item 3: compare route

- 0aa0da8 on `page-review`. New `crates/web/src/compare.rs` serves `/compare?projects=a,b`: deduped URL slugs, max four, readable-project check, route-scoped tray, seven named fields, constraint callout and a derived flip condition. No JavaScript and no global tray. Project brief links into it with the project slug.
- `python3 -m unittest tests.unit.test_reforged_ui_port -v` → RED 3 (2 failures, 1 error), then `Ran 14 tests in 0.661s — OK`. `cargo check -p concord-web` → `Finished` in 2.02s, 1 pre-existing warning.
- Candidate at `/compare?projects=lorebook,commons` at 1440/390: 2 chips, 2 cards, constraint and flip callouts, contrast 0, small targets 13, mainText 706, overflow 0; tray count 0 on `/`. Unknown-slug case `plausible,logseq` named both and showed no cards. JSON `slice2-compare.json`; screenshots `slice2-compare-{1440,390}.png`. No deploy.

## 2026-11-26 — slice 2, item 4: search anatomy

- 1049dc5 on `page-review`. `top.rs::search` now numbers rows in the server sort and adds an `EVIDENCE` line from stage, governance, licence and health (`unmeasured` where absent). `MATCHES` remains limited to typed terms visibly present in name/description. A blank query with zero projects is named as an empty catalogue, not a failed search.
- `python3 -m unittest tests.unit.test_reforged_ui_port -v` → RED 2 failures, then `Ran 16 tests in 2.746s — OK`. `cargo check -p concord-web` → `Finished` in 6.70s, 1 pre-existing warning.
- Candidate at `/search?q=governance` at 1440/390: ranks 1–7, 7 evidence lines, 1 conservative `MATCHES`, 3 `health unmeasured`, no `best match` claim, contrast 0, overflow 0, mainText 1026. JSON `slice2-search.json`; screenshots `slice2-search-{1440,390}.png`. No deploy.

## 2026-11-26 — slice 2, item 5: empty states

- 57e4f49 on `page-review`. New `crates/web/src/empty.rs` holds one voice for no selection, no comparison, no hits, an empty catalogue and no lists; `compare.rs` and `top.rs` call it. The Rust app has no vault route, so none was invented.
- `python3 -m unittest tests.unit.test_reforged_ui_port -v` → RED (missing shared module; then 2 stale guards), then `Ran 18 tests in 1.182s — OK`. `cargo check -p concord-web` → `Finished` in 0.26s, 1 pre-existing warning.
- Live candidate at compare/search/lists at 1440/390: 3/3/2 recovery links, minimum height 44px in all three, contrast 0, overflow 0. JSON `slice2-empty.json`; screenshots `slice2-empty-{compare,search,lists}-{1440,390}.png`. No deploy.

## 2026-11-26 — deploy and re-score

- fe7de05 on `page-review`. The user explicitly authorized completing the deploy remainder. `ssh thinkcentre 'cd /personal/documents/code/rust/concord && make deploy'` exited 0 in 7m 26s; live version `concord-rs 0.0.0+5e3ef21+vendor`.
- Probe canary found at 1.10:1 and removed. Live sweep at 1440/390 found contrast 0 and overflow 0 on home, project, search, compare and lists; project has 1 brief / 5 blocks; search has ranks 1–7, 7 evidence lines and 3 unmeasured; compare has 2 tray chips / 2 cards; lists has 2 recovery links at 44px.
- Score after deploy: live **5.8/10**, skeleton **7.3/10**. Visual 6.2, comprehension 6.0, decision support 5.0, interaction 5.5, responsive 5.3, robustness 7.0. Screenshots `shipped-*.png`; JSON `slice2-shipped.json`.

## 2026-11-26 — slice 3 step 1: visual cleanup

- f062d65 on `page-review`. Additive CSS repaints nav links ink, eyebrows rust, cards paper, secondary buttons paper and card-link hints rust.
- `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityVisual -v` → RED `substring not found`, then `Ran 1 test in 0.005s — OK`. No Rust change.
- Live candidate at 1440/390: contrast 0, overflow 0. A settled cascade re-read showed nav `rgb(23,21,15)`, card and secondary `rgb(247,244,236)`, link hint `rgb(156,59,37)`. The first automated read caught the injected sheet mid-cascade; the settled re-read is the recorded result. JSON `parity-visual.json`; screenshots `parity-visual-{1440,390}.png`.

## 2026-11-26 — slice 3 step 2: derived decision copy

- 4368f12 on `page-review`. `humanize_enum`, `marked_excerpt`, stage-derived choose/avoid and derived missing-field avoid copy added in Rust; search and compare share the humanizer.
- `python3 -m unittest tests.unit.test_reforged_ui_port` → `Ran 21 tests in 68.007s — OK`; `cargo check -p concord-web` → `Finished` in 51.70s with 1 pre-existing warning.
- Live candidate at 1440/390: 5 brief blocks, choose from the stated stage reason, avoid from missing licence/newcomer fields, no `complaint_first` in the brief, `…` on the truncated subtitle, contrast 0, overflow 0. JSON `parity-copy.json`; screenshots `parity-copy-{1440,390}.png`.

## 2026-11-26 — slice 3 step 3: aligned compare table

- 1c466fe on `page-review`. `/compare` now renders one field per row, one column per project, marks differing cells, and offers a server-rendered slug datalist. The tray is still URL-driven and route-scoped.
- `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityCompare -v` → `Ran 1 test in 0.302s — OK`; `cargo check -p concord-web` → `Finished` in 7.21s with 1 pre-existing warning.
- Live candidate at 1440/390: 8 rows, 3 columns, 4 differing rows marked, datalist connected, tray 2 chips, contrast 0, overflow 0. JSON `parity-compare.json`; screenshots `parity-compare-{1440,390}.png`.

## 2026-11-26 — slice 3 step 4: explained search

- a6c70ab on `page-review`. Search now prints the active sort (with a `relevance` fallback), a 0–1 health legend, a description snippet per hit and an honest note when a typed term is not visible in the row. `MATCHES` remains conservative.
- `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParitySearch -v` → `Ran 1 test in 0.002s — OK`; `cargo check -p concord-web` → `Finished` in 0.58s with 1 pre-existing warning.
- Live candidate at 1440/390: ranks 1–7, 7 snippets, sort line, health legend, 6 hidden-match notes, no `best match` claim, contrast 0, overflow 0. JSON `parity-search.json`; screenshots `parity-search-{1440,390}.png`.

## 2026-11-26 — slice 3 refinement

- accd503 on `page-review`. Exact-length descriptions get `…`; Basis says evidence is partial; compare diff cells carry a text marker, column headers link to projects, and the flip callout no longer names an unestablished lead; search cards get a 280px minimum track.
- `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityRefinement -v` → RED then `Ran 1 test in 0.620s — OK`; `cargo check -p concord-web` → `Finished` in 13.48s with 2 pre-existing warnings.
- Live candidate at 1440: subtitle `…`, Basis `partial`, 8 text-marked diff cells, 2 linked headers, new flip copy, search 3 × 362px cards, contrast 0, overflow 0. JSON `parity-refined.json`; screenshots `parity-refined-*.png`.

## 2026-11-26 — slice 3 refinement 2

- 982689c on `page-review`. Search result children now span the card grid instead of the 32px rank column; compare marks a row once in its label and states the 0–1 health scale.
- `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityRefinement -v` → `Ran 1 test in 0.058s — OK`; `cargo check -p concord-web` → `Finished` in 5.95s with 2 pre-existing warnings.
- Live candidate: evidence width 32px → 329px with the whole line readable; `Governance — differs`, 0 per-cell suffixes; health-scale callout; contrast 0 and overflow 0. JSON `parity-final2.json`; screenshots `parity-final2-*.png`.

## 2026-11-26 — mobile compare overflow

- 0a8e198 on `page-review`. A 700px media query reduces compare-table font/padding and lets the row-label cell wrap; the deployed `77ccfe2` build measured +32px horizontal overflow at 390 on `/compare`, from the table.
- `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityRefinement -v` → `Ran 1 test in 0.356s — OK`; gates `all checks passed` twice.

## 2026-11-26 — final parity re-score

- Deployed `825223f`; live version `concord-rs 0.0.0+825223f+vendor`. Canary detected at 1.10:1 and removed.
- At 1440/390: contrast 0 and overflow 0 on home, project, search, compare and lists. Search evidence is 329px/316px and readable; compare uses `Governance — differs` with 0 cell suffixes and states the 0–1 health scale.
- Final score: live **6.9/10**, skeleton **7.3/10**. Visual 7.3, comprehension 7.5, decision 7.0, interaction 6.0, responsive 5.5, robustness 7.0.
- Parity is not reached. Remaining blockers are source data (no pricing/audience/alternatives, top hit unmeasured, hidden match reason not returned), a consent gate that freezes interaction, and the 92,292px mobile project page. Inventing those fields would violate the honesty invariant, so work stopped here.

## 2026-11-26 — restore the pre-refactor UI

- User asked to go back to the version before the reforged UI port and to keep all history. Tag `reforged-ui-slice3` points at `deb9b84` (the parity work) so that version can be restored later.
- Restored `crates/web/assets/css/style.css`, `crates/web/assets/js/index.js`, `crates/web/src/lib.rs` and `crates/web/src/top.rs` from `a4590a4b` — the parent of the first refactor commit `b8e4163`. Deleted the refactor-only files `crates/web/src/compare.rs`, `crates/web/src/empty.rs` and `tests/unit/test_reforged_ui_port.py`.
- Kept the page-review milestone fix in `milestones.js` and re-applied `#board-show-all { min-height: 44px; }`, because both were page-review fixes, not reforged UI work. Docs, specs, ledger and all commits remain in history.
- Reason: the deployed hybrid still showed legacy elements and the user preferred the pre-refactor look. This is a content revert, not a history rewrite.

