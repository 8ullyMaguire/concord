# docs/specs/complaint-links-spec.md — plan card

Source: `docs/specs/complaint-links-spec.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

# The extra complaint link — §354's "at least one" (docs/REMAINING.md §26)
## 3. Decisions (delegated judgement, recorded in `docs/QUESTIONS.md` as Q4)
from the wrong end. §3.4 of `docs/specs/frontend-spec.md` lists linked complaints as required
`DeleteFeatureComplaint`-shaped work stays out until it is answered. `docs/REMAINING.md` §210
| the wiring cannot be swapped | `tests/e2e/feature_ui_mutants.py`: the path swapped to the read route, the control never wired, the list not re-read after the write |

## Copy-pasteable code / commands

grep -rn "LinkComplaint(" internal/ | grep -v _test    ->  the definition, and no caller

POST /api/v1/projects/{project_id}/features/{id}/complaints
  body:  {"complaint_id": 41}
  200 -> {"feature_id": 12, "complaints": [ ...the full list, as the read route returns... ]}
  400 -> the complaint is not validated (store.ErrInvalid, in the store's words)
  403 -> the actor is not a contributor
  404 -> the feature is not in this project, OR the complaint is not in this project,
         OR either id does not exist (404 and never 403: a 403 confirms the id is real)

func (d *DB) LinkComplaint(ctx context.Context, projectID, featureID, complaintID int64) error

## Verification command and expected output

and reads landed first, so every schema dump and every read test says the surface exists.** What
## 2. What the pass must be able to say when it is done
**No unlink route in this pass.** A feature must keep at least one validated complaint, so a
1. `requireWriteActor` — the consent/guest gate every write goes through.
after this pass, and one before it (none), so the change costs nothing and removes the trap.
| the write exists and is reachable | httpapi test: POST → 200, the list grows, `feature_complaints` has the row |
| the same-project rule on the COMPLAINT | store test: a complaint in another project → `ErrNotFound`, no row written |
| the same-project rule on the FEATURE | store test: a feature in another project → `ErrNotFound` |
| the validated rule | store test: an open complaint → `ErrInvalid` |
| idempotence | store test: two calls, one row |
| the audit | httpapi test: an `audit_log` row for the project naming the feature and the complaint |
| the role gate | httpapi test: a non-contributor → 403; a guest without consent → 401 |
| the page offers it and can be used | browser test: the select lists the eligible complaint, the attach click grows the count AND the list |

## RED/GREEN evidence

No RED/GREEN evidence was recorded in the source document.
