# docs/plans/curation-queue.md — plan card

Source: `docs/plans/curation-queue.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

**Depends on:** M1 of `docs/plans/moderation.md` (shipped, commit `4c8be43`).
**Supersedes:** nothing. Extends `docs/specs/moderation-spec.md` §7 (the modlog page) with the
| `/edits` opens on `status=pending`, `voted=not_voted`, bots excluded, user-submitted only, **oldest first** ("A queue is worked from the end that has been waiting longest") | `frontend/src/pages/edits/Edits.tsx:10-22` |
| the filter set: `target_type`, `target_id`, `status`, `operation`, `voted`, `user_id`, `is_favorite`, `is_bot`, `include_user_submitted`, `sort`, `direction`, page/per_page | `frontend/src/components/list/EditList.tsx:73-105` |
| the applied history is a separate page (`/audits`) with its own filters | `frontend/src/pages/audits/Audits.tsx` |
| taxonomy proposals + consents + synchronous ratification at a charter quorum, with self-consent and eligibility refused | `internal/store/taxonomy.go:98,225,271,549`; table `taxonomy_proposals` + `taxonomy_consents` (`migrations/0015_tag_taxonomy_quorum.sql:42,76`) | working, has a page (`/taxonomy`) |
| capability claims with confirm/dispute quorum (`CapQuorum=2`, `CapDisputeQuorum=2`, one row per user, author excluded) | `internal/store/capabilities.go:37-68`, `0021_capabilities.sql:57` | working |
## 5. Data model — `internal/db/migrations/0035_curation_reviews.sql`
Create the file in §5 above at `internal/db/migrations/0035_curation_reviews.sql`.
ssh thinkcentre 'D=/tmp/curation-check.db; rm -f $D; cd /personal/documents/code/projects/concord && for f in internal/db/migrations/*.sql; do sqlite3 $D < $f || break; done; sqlite3 $D "select kind, count(*) from curation_votes group by 1;"'
	// The curation queue (§4 of docs/plans/curation-queue.md). One read over proposals and
 * The curation queue (docs/plans/curation-queue.md). One list over taxonomy proposals,

## Copy-pasteable code / commands

-- Reviews of a moderation act: endorse or contest.
--
-- M1's acts are unilateral and reversible, and neither of those makes them REVIEWABLE: a
-- reader who believes a removal was wrong can only undo it, which is a write, and there is
-- nowhere to record "I looked at this and disagreed" without doing one. This table is that
-- record.
--
-- It deliberately applies nothing. A contest raises the act in the queue and marks it
-- contested; it does not reverse it, because an automatic reversal at quorum would hand
-- every removal to whoever organises three people first. Reversal stays a deliberate act
-- with a named actor in the log.
CREATE TABLE act_reviews (
    audit_id  INTEGER NOT NULL REFERENCES audit_log(id) ON DELETE CASCADE,
    user_id   INTEGER NOT NULL REFERENCES users(id),
    vote      INTEGER NOT NULL CHECK (vote IN (1,-1)),
    rationale TEXT NOT NULL DEFAULT '',
    at        REAL NOT NULL,
    PRIMARY KEY (audit_id, user_id)
);

CREATE INDEX idx_act_reviews_audit ON act_reviews(audit_id);

-- "Who has already voted on what", over every vote-backed kind in the queue.
--
-- The queue asks two questions of every row -- how many said yes, and has this reader said
-- anything -- and without this view each question is written once per proposal table, with
-- a different id column name each time. A VIEW, not a table: the consent rows are the truth,
-- and a copy here would be a second place to fall out of step with a ratification.
CREATE VIEW curation_votes AS
    SELECT 'taxonomy' AS kind, proposal_id AS ref_id, user_id FROM taxonomy_consents
    UNION ALL
    SELECT 'strategy', proposal_id, user_id FROM strategic_weight_consents
    UNION ALL
    SELECT 'act', audit_id, user_id FROM act_reviews;

go test ./internal/db/ -run TestMigrate -count=1

ssh thinkcentre 'D=/tmp/curation-check.db; rm -f $D; cd /personal/documents/code/projects/concord && for f in internal/db/migrations/*.sql; do sqlite3 $D < $f || break; done; sqlite3 $D "select kind, count(*) from curation_votes group by 1;"'

## Verification command and expected output

(`/personal/documents/code/projects/concord` on thinkcentre); the expected output is quoted
**Verify:**
go test ./internal/db/ -run TestMigrate -count=1
Expected: `ok  	git.polarisocial.xyz/concord/concord/internal/db`.
Expected: no output (all three kinds empty), and no error. A view that does not compile fails
### Step 2 — the read model, failing test first
		t.Logf("ratify answered %v (expected: not enough consents yet)", err)
go test ./internal/store/ -run TestCuration -count=1
Expected: `undefined: CurationFilter`, `undefined: d.ListCuration` — a build failure, which is the
**Verify:**
gofmt -l internal/store && go vet ./internal/store/ && go test ./internal/store/ -run TestCuration -count=1
Expected: no file listed by `gofmt -l`, then `ok  	git.polarisocial.xyz/concord/concord/internal/store`.
**Verify:**
go test ./internal/store/ -run 'TestCuration|TestReview' -count=1
Expected: `ok`. Add a review test before moving on:
**Verify:**
go test ./internal/httpapi/ -run TestCuration -count=1
Expected: `BUILD-OK`, then `ok` (or "no tests to run", which is fine until Step 7 adds them).
**Verify:**
Expected: `BUILD-OK`, and `200` from a locally running server. `TestEveryAPIRouteIsDeclaredWithAReaderOrAReason`

## RED/GREEN evidence

red state for a package-level API.
Expected: ends with `all checks passed` and exit 0. If `internal/httpapi` times out, the budget in
not that a test failed — re-run and read the last `--- FAIL` line, if any.
