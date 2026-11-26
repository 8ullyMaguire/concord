# docs/plans/field-reports-write.md — plan card

Source: `docs/plans/field-reports-write.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

inventory, and the three parts of the surface deliberately NOT routed, are in `docs/REMAINING.md`
Spec: `docs/specs/field-reports-write-spec.md`. Each step names its verification command and what
`tests/e2e/project_panels_e2e.py`: one test that files a report through the form and asserts the panel
`tests/e2e/project_ui_mutants.py`: four mutants — the create posts to the read route (no method, wrong
Verification: `python3 tests/e2e/project_ui_mutants.py` → 4/4 killed (and the existing ones still
- `docs/REMAINING.md` §28 + the header line + the numbers.

## Copy-pasteable code / commands

	if report.Removed {
		return FieldOwnerResponse{}, fmt.Errorf(
			"%w: report %d was removed, so it takes no new replies", ErrNotFound, reportID)
	}

type createFieldReportReq struct {
	Version, UseCase, Environment, Scale, Duration, Outcome, MigratedTo,
	Caveats, Workaround, Advice string
}

func (s *Server) handleCreateFieldReport(w http.ResponseWriter, r *http.Request)
func (s *Server) handleRespondToFieldReport(w http.ResponseWriter, r *http.Request)
func (s *Server) requireReportInProject(w http.ResponseWriter, r *http.Request, projectID int64) (store.FieldReport, bool)

	r.Post("/api/v1/projects/{project_id}/field-reports", s.handleCreateFieldReport)
	r.Post("/api/v1/projects/{project_id}/field-reports/{report_id}/responses", s.handleRespondToFieldReport)

## Verification command and expected output

Verification: `go test ./internal/store/ -run FieldReport -count=1` → ok, plus a new test in
Verification: `go build ./...`, then `go test ./internal/httpapi/ -run FieldReportWrite -count=1`.
Verification: `go test ./internal/httpapi/ -run FieldReportWrite -count=1 -v` → all pass.
`tests/e2e/project_panels_e2e.py`: one test that files a report through the form and asserts the panel
  `RespondToFieldReport` (the gate refuses a LIVE method that carries an unreachable reason, so it
- `make verify && make gates && make e2e` → all exit 0; commit, push both remotes, deploy both

## RED/GREEN evidence

  auth-before-project ordering, `is_owner` taken from the body, the outcome passed through unchecked.
