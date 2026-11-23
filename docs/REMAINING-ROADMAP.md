# Concord — remaining work roadmap (dispositions)

**Created 2026-11-23 (delegated best judgement).** `REMAINING.md` is a 39,298-word evidence log: every section
answers "what happened and how we proved it". That is valuable and it is not a queue — the 2026-11-07 review found
that a to-do list longer than the design makes every session start with what is left instead of what is wanted. This
file is the queue; `REMAINING.md` stays as the evidence and is not rewritten.

## Dispositions

| item | disposition | next action | closing evidence | source |
|---|---|---|---|---|
| R12 webhook endpoint returns 500: unit sets no secret | OWNER | Owner supplies the Forgejo webhook secret; manager does not invent or paste one | `/api/v1/webhook/forgejo` answers the signed call, and a redelivery is idempotent | `REMAINING.md` §34.5 |
| `repo_url` stated for 0 of 56 projects; `cmd/healthsync` fatals | OWNER | Owner names the repository URLs (Q5); manager does not guess them | `cmd/healthsync` completes and `concord-healthsync.timer` can be enabled without a guaranteed failure | `REMAINING.md` §34.5 |
| `health_score` is 0 for every project | OWNER + DATA | Same Q5 data half; the dash in the catalogue is the honest current state | a measured score is published or the field is declared permanently unmeasured | `REMAINING.md` §34.5 |
| R13/R14 untouched | NOT NOW | Do not start; they are deliberately unblocked but not selected | reopen only by writing the milestone and its gate into `PLAN-r4` | `REMAINING.md` §34.5 |
| Guest navigation reachability | BRIEF READY, DELEGATE | Hand `10-Projects/briefs/concord-navigation-reachability.md` to one member agent | the brief's checklist passes against the live DOM, with named commands | estate brief `094e4fc0`; gate B17 |
| REMAINING-route test coverage | DO IN SLICES | Start with write routes named by the project's own counter; no whole-suite run on this host | the counter's untested-route number drops with a named test file and command | `reviews/concord.md` C3 / estate queue row |

## Rules

- A row leaves this table only with a commit hash and one line of gate output; `DEFERRED`/`REFUSE` rows do not count
  as steps.
- Owner rows stay owner rows. A secret, a repository URL or a data decision is not filled in by the manager.
- Evidence stays in `REMAINING.md` and the spec. This file never restates a measured number that a gate already owns,
  because a copied number becomes a second thing to keep green.
- A product-code row is handed to one member agent with a brief; it is not edited directly under the manager boundary.

This is a queue declaration, not a claim that any row is complete.
