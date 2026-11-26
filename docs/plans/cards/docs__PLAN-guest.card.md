# docs/PLAN-guest.md — plan card

Source: `docs/PLAN-guest.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Implements `docs/specs/guest-interactions-spec.md`. Every step ends with the command that
## Step 1 — Migration `0027_guest_interactions.sql`
File: `internal/db/migrations/0027_guest_interactions.sql` (new).
- `scripts/check_doc_numbers.py`: the migration count `26` → `27` (wherever it asserts it).
- `docs/REMAINING.md`: the same number and the table count if it moved (it does not; nothing
/usr/bin/python3 scripts/check_doc_numbers.py                          # expect: all N numbers agree
/usr/bin/python3 -m pytest tests/e2e/guest_e2e.py -q --no-header 2>&1 | tail -5
File: `tests/e2e/guest_e2e.py` (new). Tests, each with its own `X-Forwarded-For` (the rate
`tests/e2e/guest_ui_mutants.py` (new), same shape as `consensus_ui_mutants.py` (which shares
/usr/bin/python3 tests/e2e/guest_ui_mutants.py 2>&1 | tail -8
   **This step named `docs/CONFIGURATION.md`, which does not exist** — there is no such file in
   this tree, and the environment facts live in `docs/HANDOFF.md`'s "Environment facts" section.

## Copy-pasteable code / commands

-- Guests, consent, and the MAU read that closes the door.
--
-- A guest is a real users row. Everything a guest does already points at a
-- users.id (47 columns carry `REFERENCES users(id)`), so a parallel guests table
-- would mean a second owner column on all of them or a nullable one -- two
-- sources of truth for "who did this", which this schema has already paid for.
--
-- password_hash stays '' for a guest, which the existing code already reads as
-- "cannot log in" (0003's comment; Login refuses it explicitly).

ALTER TABLE users ADD COLUMN is_guest INTEGER NOT NULL DEFAULT 0;

-- When the visitor accepted the cookie notice. NULL = not accepted. Stamped on
-- the identity when there is one, so the record survives the browser.
ALTER TABLE users ADD COLUMN consented_at REAL;

-- The MAU read is COUNT(DISTINCT actor_id) over a 30-day window, on the request
-- path of every guest write. Without this index that is a full scan of the audit
-- log each time.
CREATE INDEX IF NOT EXISTS idx_audit_actor_created ON audit_log(actor_id, created_at);

-- Guests are looked up by this flag when the operator surface counts them.
CREATE INDEX IF NOT EXISTS idx_users_is_guest ON users(is_guest);

cd /home/alvaro/code/projects/concord
rm -f /tmp/g1.db && CONCORD_DB=/tmp/g1.db ./bin/concord -migrate-only 2>&1 | tail -2
sqlite3 /tmp/g1.db "SELECT COUNT(*) FROM schema_migrations;"           # expect 27
sqlite3 /tmp/g1.db "PRAGMA table_info(users);" | grep -c is_guest      # expect 1
sqlite3 /tmp/g1.db "PRAGMA index_list(audit_log);" | grep -c idx_audit_actor_created  # expect 1
/usr/bin/python3 scripts/check_doc_numbers.py                          # expect: all N numbers agree

package store

// mauWindowDays is the "M" in MAU, as a constant rather than a setting: it is the
// definition of the word, not a policy knob. The configurable number is the limit.
const mauWindowDays = 30

// GuestStatus is what the UI and the operator surface read.
type GuestStatus struct {
	// Allowed is false when the limit is reached or guests are switched off.
	Allowed bool `json:"allowed"`
	// MAU is distinct accounts with a recorded action inside the window.
	MAU int `json:"mau"`
	// Limit is the configured threshold; 0 means guests are switched off.
	Limit int `json:"limit"`
	// WindowDays is the window MAU was counted over.
	WindowDays int `json:"window_days"`
	// Guests is how many guest identities exist, and StaleGuests how many were
	// created more than WindowDays ago and never folded -- the operator's number
	// for the retention decision this pass deliberately does not make.
	Guests      int `json:"guests"`
	StaleGuests int `json:"stale_guests"`
}

## Verification command and expected output

later is needed to verify anything earlier.
Baseline before step 1, measured on the tree this plan NAMES — `c145179`, by the same gate that
grew by a quarter while the pass was written, which is why this line names a tree instead of saying
"current". The pass ended at 1028 Go tests and schema 27 at `8bc99c7` (historical), with 282 e2e
Verify:
Expected: `27`, `1`, `1`, and the doc gate's success line. If `-migrate-only` does not exist,
	// for the retention decision this pass deliberately does not make.
// people to sign up", and counting the guests themselves would let the gate
// RecordConsent stamps the identity's acceptance. The cookie is the gate the
Each test states its claim, and each was chosen so a wrong implementation fails it:
5. `TestEveryColumnThatCarriesAUserIsFolded` — **the completeness gate.** Derives the real list
   from the migrated test DB: every `PRAGMA foreign_key_list(t)` row pointing at `users`, plus
7. `TestTheFoldIsAllOrNothing` — make one fold statement fail (drop a table inside the test's
   own transaction scope, or pass a guest id whose rows violate a UNIQUE), assert no table
Verify:
go test ./internal/store/ -run 'Guest|MonthlyActive|Fold|Promote|Consent|EveryColumn' -count=1 -v 2>&1 | tail -30
Expected: every named test PASS, 0 FAIL.
Prove the completeness gate can fail (it is the one gate in this plan whose failure mode is
# temporarily add a column the fold does not name, and watch the gate go red
go test ./internal/store/ -run TestEveryColumnThatCarriesAUserIsFolded -count=1   # PASS

## RED/GREEN evidence

# temporarily add a column the fold does not name, and watch the gate go red
2. **Two defects were found by the BROWSER, after every Go gate was green, and both made the fold
   one mutant SURVIVED because the sentence it mutated is spoken in two places, so mutating one left
   one mutant was never applied is the failure this whole file's §"what would make me stop" is about.
