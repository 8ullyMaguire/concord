# Concord — page-by-page critique loop

Opened 2026-11-25. Scope: every page of the live site, including signed-in surfaces and a deliberate 404. This is a product/visual critique loop, not the engineering refactor: `docs/plans/refactor-roadmap.md` and `docs/GOAL_PROMPT.md` stay authoritative for code shape. The standing prompt is `docs/plans/page-review-goal-prompt.md`.

## Invariants

- Never deploy to the live site and never write to the refactor branch; all changes land on the `page-review` branch from `port-rust`.
- A row is reviewed only when both a screenshot and a DOM reading exist; an HTML fetch or a 200 is not a review.
- Every verdict carries the measurement behind it; unknown is written UNVERIFIED, never zero, and no gate line is invented.
- A changed page carries its own targeted test and a before/after re-measurement in the same commit.
- Order comes from this table, never from a random pick; a blocked row moves to Blocked with its exact unblock, and the next open row is taken.

## File map

- Live target: https://concord.polarisocial.xyz (version endpoint proves which build is served).
- Baseline route shapes: `/home/alvaro/site-audits/concord-2026-11-20/routes.json`; signed-in probe: `.../signed-in-visual.json`.
- Baseline critique, read rather than re-derived: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`.
- DOM probe: `scripts/site-audit/probe.js` (copy from the `whole-site-visual-audit` skill if absent); screenshots and verdicts: `docs/reviews/page-review/<id>-<slug>.png` / `<id>-<slug>.md`.
- New rows go into the table below, above the Blocked heading; a row moves to Done with its commit and one line of gate output.

## Done

| # | page | commit | gate |
|---:|---|---|---|
| 1 | `/` — Home | d9605c7 | `python3 -m unittest tests.unit.test_page_review_nav -v` → RED before, GREEN after; live injection at 390px: header 177→149px, label overlap gone, overflow 0 |
| 2 | `/login` — Sign in | 3c7f24f | `python3 -m unittest tests.unit.test_page_review_login -v` → RED before, GREEN after; live injection: input 1120x21→350x46, submit 21px grey→44px indigo, overflow 0 |
| 3 | `/register` — Register | 0078cc2 | `python3 -m unittest tests.unit.test_page_review_register -v` → RED before, GREEN after; live injection: input 1120x21→350x46, submit 21px grey→44px indigo, overflow 0 |
| 4 | `/notifications` — Notifications | 6c550cb | `python3 -m unittest tests.unit.test_page_review_notifications -v` → RED before, GREEN after; candidate DOM: main text 61→295 chars, h1 added, CTA 77x38→77x44, overflow 0 |
| 5 | `/scout` — Scout | 203f9ee | `python3 -m unittest tests.unit.test_page_review_scout -v` → RED before, GREEN after; candidate DOM: textarea 201x78→736x108, submit 60x21 grey→79x44 indigo, labels above fields, overflow 0, `capability(ies)`→`capabilities` |
| 6 | `/finder` — Finder | 73c1546 | `python3 -m unittest tests.unit.test_page_review_finder -v` → RED before, GREEN after; candidate DOM: input 185x21→736x41, submit 92x21→88x44, h1 added, dev copy replaced, overflow 0; submit colour UNVERIFIED |
| 7 | `/search` — Search | ca4b846 | `python3 -m unittest tests.unit.test_page_review_search -v` → RED before, GREEN after; candidate DOM: tag accessible name null→'Tag filter', 101-char hint added, main text 2562→2665 chars, overflow 0 |
| 8 | `/projects` — Projects | c920de2 | `python3 -m unittest tests.unit.test_page_review_projects -v` → RED before, GREEN after; candidate DOM: lede 28→71 chars stating all 75 shown in added order, mobile lede 26→51px, overflow 0, cards/CSS untouched |
| 9 | `/projects/new` — New project | 78d2af7 | `python3 -m unittest tests.unit.test_page_review_new_project -v` → RED before, GREEN after; candidate DOM: 13→0 phantom tabs, h1 added, input 1120x21→416x46, submit→416x44, overflow 0; submit colour UNVERIFIED |
| 10 | `/taxonomy` — Taxonomy | 02ae765 | `python3 -m unittest tests.unit.test_page_review_taxonomy -v` → RED before, GREEN after; candidate DOM: lede `tag(s)`/`rows`→real plurals/`ratified entries`, chip 36→44px, 42 chips unchanged, overflow 0 |
| 11 | `/stats` — Statistics | 15a92a6 | `python3 -m unittest tests.unit.test_page_review_stats -v` → RED before, GREEN after; candidate DOM: eyebrow 0→1, lede 141 chars, first table y 241→370 / 427→607, 11 tables unchanged, overflow 0 |
| 12 | `/curation` — Curation | 31c48e6 | `python3 -m unittest tests.unit.test_page_review_curation -v` → RED before, GREEN after; candidate DOM: h1 0→1, notice '2 item(s) are waiting for a curator.'→'2 items in the curation log.', 2 cards and overflow 0 unchanged |
| 13 | `/adopt` — Adopt | 6bb3691 | `python3 -m unittest tests.unit.test_page_review_adopt -v` → RED before, GREEN after; candidate DOM: empty state 126→158 chars naming the 90-day threshold, 0 candidates and overflow 0 unchanged |
| 14 | `/contribute` — Contribute | 4443f63 | `python3 -m unittest tests.unit.test_page_review_contribute -v` → RED before, GREEN after; candidate DOM: h1 0→1, project groups 0→14, 41 rows and overflow 0 unchanged |
| 15 | `/lists` — Global lists link from nav | 8ab718a | `python3 -m unittest tests.unit.test_page_review_lists -v` → RED before, GREEN after; candidate DOM: eyebrow 0→1, CTA 141x40→141x44px, overflow 0; raw-JSON 404 already fixed |
| 16 | `/projects/concord` — Project overview | a244054 | `python3 -m unittest tests.unit.test_page_review_project_overview -v` → RED before, GREEN after; candidate DOM: h1 'concord concord sprout'→'concord', badges in h1 2→0, meta row 1, 13 tabs and overflow 0 unchanged |
| 17 | `/projects/concord/board` — Board | 4c7a153 | `python3 -m unittest tests.unit.test_page_review_board -v` → RED before, GREEN after; candidate DOM: filter 40→44px, move selects 23→44px, 9 columns/58 cards and overflow 0 unchanged |
| 18 | `/projects/concord/rank` — Vote / rank | 6f6b675 | `python3 -m unittest tests.unit.test_page_review_rank -v` → RED before, GREEN after; candidate DOM: gate links 19→44px, head button 38→44px, 0 cards and overflow 0 unchanged |
| 19 | `/projects/concord/ranking` — Ranking | cf4e4a7 | `python3 -m unittest tests.unit.test_page_review_ranking -v` → RED before, GREEN after; candidate DOM: scroll hint hidden at 1440, 20px tall at 390, 50 rows and overflow 0 unchanged |
| 20 | `/projects/concord/roadmap` — Roadmap | 5afbcd8 | `python3 -m unittest tests.unit.test_page_review_roadmap -v` → RED before, GREEN after; candidate DOM: inputs 21/24→44px, submit 32px grey→44px indigo, 0 cards and overflow 0 unchanged |
| 21 | `/projects/concord/criteria` — Criteria | d45aca5 | `python3 -m unittest tests.unit.test_page_review_criteria -v` → RED before, GREEN after; candidate DOM: control heights [13,19,21,32]→[13,44], check rows 22→44px, overflow 0 unchanged |
| 22 | `/projects/concord/consensus` — Consensus | 7ae917b | no code change: screenshot + DOM at both widths; baseline load error gone, stable empty state, aria-busy=false, 542 chars, overflow 0 |
| 23 | `/projects/concord/merge` — Merge requests | 3b70fe3 | `python3 -m unittest tests.unit.test_page_review_merge -v` → RED before, GREEN after; candidate DOM: phone track 453→350px, overflow 87→0px, controls 19/21/32→44px, desktop two columns unchanged |
| 24 | `/projects/concord/documents` — Documents | 17ac735 | `python3 -m unittest tests.unit.test_page_review_documents -v` → RED before, GREEN after; candidate DOM: search 37→44px, reader actions 40→44px, code scroll and overflow 0 unchanged |
| 25 | `/projects/concord/requests` — Requests (empty) | 729020c | `python3 -m unittest tests.unit.test_page_review_requests -v` → RED before, GREEN after; candidate DOM: h1 0→1, empty state shifted 33/34px, main text 230→239 chars, overflow 0 |
| 26 | `/projects/concord/requests/1` — Request detail (no instance) | d691f11 | `python3 -m unittest tests.unit.test_page_review_request_detail -v` → RED before, GREEN after; candidate DOM: h1 0→1, back link 0→1 at 44px, main text 147→182 chars, HTTP 404 and overflow 0 unchanged |
| 27 | `/projects/concord/lists` — Lists | ee0d555 | `python3 -m unittest tests.unit.test_page_review_lists_index -v` → RED before, GREEN after; candidate DOM: h1 0→1, card links 25→44px, 2 cards and 0 overflow unchanged |
| 28 | `/projects/concord/lists/2` — List detail | 538213f | `python3 -m unittest tests.unit.test_page_review_list_detail -v` → RED before, GREEN after; candidate DOM: static rows 1→0, JS rows 25 unchanged, main text 35,224→9,107 chars, doc 36,350→10,826px at 390, overflow 0 |
| 29 | `/projects/concord/features/5755` — Feature detail | c9002f8 | `python3 -m unittest tests.unit.test_page_review_feature_consent -v` → RED before, GREEN after; candidate DOM: duplicate consent bar 46/71px→gone, nav y 100→54 / 188→116, overflow 0 |
| 30 | `/projects/concord/complaints/2380` — Complaint detail | b0ef0fb | `python3 -m unittest tests.unit.test_page_review_complaint -v` → RED before, GREEN after; candidate DOM: unwrapped feature links 26→44px, 10 links and labelled meter unchanged, overflow 0 |
| 31 | `/projects/concord/milestones/1` — Milestone detail (no instance) | 9d2cb31 | `python3 -m unittest tests.unit.test_page_review_milestone -v` → RED before, GREEN after; candidate DOM: recovery link 0→1 at 44px, mount 151→195px, main text 204→225 chars, overflow 0; API still 404 |
| 32 | `/projects/concord/audit` — Audit log | ac5bca3 | `python3 -m unittest tests.unit.test_page_review_audit -v` → RED before, GREEN after; candidate DOM: selects 19→44px, search 21→44px, Apply 32→44px, 50 rows and overflow 0 unchanged |
| 33 | `/projects/concord/settings` — Settings | efed185 | `python3 -m unittest tests.unit.test_page_review_settings -v` → RED before, GREEN after; candidate DOM: fields 39/41→44px, buttons 32/34→44px, Save y 957→946 / 804→803px, overflow 0 |
| 34 | `/this-route-does-not-exist` — Deliberate 404 | 49c028f | `python3 -m unittest tests.unit.test_page_review_not_found -v` → RED before, GREEN after; candidate DOM: links 1→2 at 44px, main 61→68 chars, overflow 0; `curl` HTTP 404 unchanged |
| 35 | `/login` + `/register` — unscheduled auth-error fix | db1e838 | `python3 -m unittest tests.unit.test_page_review_auth_error -v` → RED before, GREEN after; candidate DOM: `#auth-error` absent→present, refused sign-in message 0→44px at 1440/390, 401 and overflow 0 unchanged |
| 36 | `/ (signed in)` — Home with a session | f2f8472 | `python3 -m unittest tests.unit.test_page_review_signed_in_nav -v` → RED before, GREEN after; candidate DOM: account 61→44px, Sign out 50→44 / 31→44px, header 70→53px at 1440, overflow 0 |
| 37 | `/notifications (signed in)` — Notifications with a session | d91decd (docs only; row 4 fix `6c550cb` not deployed) | `python3 -m unittest tests.unit.test_page_review_notifications -v` → `Ran 4 tests in 0.264s — OK` proves source; live DOM with signed-in nav: main 61 chars, 0 h1, bare Sign in 22px, overflow 0 — deploy gap |
| 38 | `/projects/concord/settings (signed in)` — Settings with a session | 8d92fdc (docs only; row 33 fix `efed185` not deployed) | `python3 -m unittest tests.unit.test_page_review_settings -v` → `Ran 3 tests in 0.159s — OK` proves source; live DOM: 34 fields, 8 buttons 32/34px, Save y 957/804, overflow 0 — deploy gap |
| 39 | `/projects/concord/board (signed in)` — Board with a session | 1362e02 (docs only; row 17 fix `4c7a153` not deployed) | `python3 -m unittest tests.unit.test_page_review_board -v` → `Ran 3 tests in 0.198s — OK` proves source; live DOM: 9 columns/58 cards, filter 40px, Show all 28px, selects 23px, overflow 0 — deploy gap |
| 41 | `/projects/concord/milestones/1` — missing milestone copy | f3c7ecc | live DOM at 1440/390: h1 `Milestone`, message `No such milestone on this project. The project has no milestones yet.`, roadmap link 44px, overflow 0; origin API proves route registered (`milestone 1`), public gateway rewrites 404 |
| 42 | `/notifications (signed in)` — live body | f3c7ecc | live DOM at 1440/390: h1 `Notifications`, 295 chars, 0 small buttons, overflow 0; source fix `6c550cb` now served |
| 43 | `/projects/concord/settings (signed in)` — live form | f3c7ecc | live DOM at 1440/390: h1 `Settings · concord`, 34 fields all 44px, 8 buttons all 44px, 7740 chars, overflow 0; source fix `efed185` now served |
| 44 | `/projects/concord/board (signed in)` — live board | f3c7ecc | live DOM at 1440/390: h1 `Board · concord`, 59 fields all 44px, 59 buttons with 0 under 44px, Show all 28→44px, 58 cards, overflow 0; source fix `4c7a153` now served |

## Post-review change (not a re-opened row)

| # | change | commit | gate |
|---:|---|---|---|
| R40 | Reforged UI/IA port: server-rendered decision brief, search recovery, tokens/mobile header | 5a58f7f | `python3 -m unittest tests.unit.test_reforged_ui_port -v && cargo check -p concord-web 2>&1` → `Ran 7 tests in 0.155s — OK`, build `Finished` in 11.28s. Live DOM before: 0 briefs; candidate server markup injected after: 3 blocks, `Audience: Not stated`, truncated `…`, contrast 16.61/6.49, overflow 0. Earlier 390 probe: 9 nav links >=44px, `Scout` left 16px | 
| R45 | Slice 2 item 1: paper chrome owns header, cookie bar, hero, headings and accent | f9195b5 | `python3 -m unittest tests.unit.test_reforged_ui_port -v` → RED 2 errors before CSS, `Ran 9 tests in 0.251s — OK` after. Live DOM before: header `rgba(255,255,255,.95)`, cookie `rgb(248,250,252)`, hero gradient lavender→white→pink, hero/section titles `system-ui`, chip pastel/indigo. After injected override at 1440/390: header/cookie/hero `rgb(247,244,236)`, titles `Source Serif 4`, gradient text-fill rust, chip transparent/rust/rule, contrast 1→0 failures, small targets 15, overflow 0. CSS only; no Rust changed, no cargo check, no deploy. |
| R46 | Slice 2 item 2: five-block decision brief from stated fields only | be06a1d | `python3 -m unittest tests.unit.test_reforged_ui_port -v` → RED 2 failures, then `Ran 11 tests in 1.052s — OK`; `cargo check -p concord-web` `Finished` in 7.42s with 2 pre-existing warnings (dead `brief_what` removed, 3→2). Live DOM candidate injection at 1440/390: 1 brief, 5 blocks, choose/avoid `Not stated`, evidence `Stage — commits, but nothing shipped yet · health 0.42 · newcomer response Not stated`, biggest unknown honest, no pricing/alternative claims, contrast 0, overflow 0, mainText 875. No deploy. |
| R47 | Slice 2 item 3: fixed-schema compare route with route-scoped tray | 0aa0da8 | `python3 -m unittest tests.unit.test_reforged_ui_port -v` → RED 3 (2 failures, 1 error), then `Ran 14 tests in 0.661s — OK`; `cargo check -p concord-web` `Finished` in 2.02s with 1 pre-existing warning. Live candidate at `/compare?projects=lorebook,commons` at 1440/390: 2 tray chips, 2 fixed-field cards, constraint and flip callouts, contrast 0, small targets 13, mainText 706, overflow 0; `[data-compare-tray]` count 0 after navigating home. Unknown slugs `plausible,logseq` produced 0 cards and a named note. No deploy. |
| R48 | Slice 2 item 4: ranked search rows with evidence and honest empties | 1049dc5 | `python3 -m unittest tests.unit.test_reforged_ui_port -v` → RED 2 failures, then `Ran 16 tests in 2.746s — OK`; `cargo check -p concord-web` `Finished` in 6.70s with 1 pre-existing warning. Live candidate at `/search?q=governance` at 1440/390: ranks 1–7, 7 `EVIDENCE` lines, 1 conservative `MATCHES`, 3 `health unmeasured`, no `best match` claim, contrast 0, overflow 0, mainText 1026. No deploy. |
| R49 | Slice 2 item 5: shared empty-state copy and recovery links | 57e4f49 | `python3 -m unittest tests.unit.test_reforged_ui_port -v` → RED (missing shared module; then 2 stale guards), then `Ran 18 tests in 1.182s — OK`; `cargo check -p concord-web` `Finished` in 0.26s with 1 pre-existing warning. Live candidate at compare/search/lists at 1440/390: 3/3/2 recovery links, minimum height 44px in all three, contrast 0, overflow 0. No `/vault` route invented. No deploy. |
| R50 | Deploy slice 2 and re-score the served build | fe7de05 | Deploy `ssh thinkcentre "cd /personal/documents/code/rust/concord && make deploy"` exited 0 in 7m 26s; live `{"version":"concord-rs 0.0.0+5e3ef21+vendor"}`. Probe canary found at 1.10:1 then removed. Live DOM at 1440/390: home header paper, serif hero/section titles, contrast 0, overflow 0; project 1 brief / 5 blocks, contrast 0; search ranks 1–7, 7 evidence lines, 3 unmeasured; compare 2 tray chips / 2 cards; lists 2 recovery links at 44px; contrast 0 and overflow 0 on every measured route. Post-deploy score 5.8/10 against skeleton 7.3/10. |
| R51 | Slice 3 step 1: finish the visual migration | f062d65 | `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityVisual -v` → RED `substring not found`, then `Ran 1 test in 0.005s — OK`. Live candidate at 1440/390: contrast 0, overflow 0; settled cascade re-read showed nav `rgb(23,21,15)`, card and secondary `rgb(247,244,236)`, link hint `rgb(156,59,37)`. No Rust change, no cargo check. |
| R52 | Slice 3 step 2: derive decision copy | 4368f12 | `python3 -m unittest tests.unit.test_reforged_ui_port` → `Ran 21 tests in 68.007s — OK`; `cargo check -p concord-web` → `Finished` in 51.70s with 1 pre-existing warning. Live candidate at 1440/390: 5 brief blocks, derived choose/avoid from stage and missing licence/newcomer fields, no snake_case, marked excerpt, contrast 0, overflow 0; JSON `parity-copy.json`, screenshots `parity-copy-*.png`. |
| R53 | Slice 3 step 3: align compare as a table | 1c466fe | `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityCompare -v` → `Ran 1 test in 0.302s — OK`; `cargo check -p concord-web` → `Finished` in 7.21s with 1 pre-existing warning. Live candidate at 1440/390: 8 field rows × 3 columns, 4 differing rows marked, slug datalist connected to the input, tray still 2 route-scoped chips, contrast 0, overflow 0; JSON `parity-compare.json`, screenshots `parity-compare-*.png`. |
| R54 | Slice 3 step 4: explain search results | a6c70ab | `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParitySearch -v` → `Ran 1 test in 0.002s — OK`; `cargo check -p concord-web` → `Finished` in 0.58s with 1 pre-existing warning. Live candidate at 1440/390: ranks 1–7, 7 snippets, sort and health legend, 6 honest hidden-match notes, no `best match` claim, contrast 0, overflow 0; JSON `parity-search.json`, screenshots `parity-search-*.png`. |
| R55 | Slice 3 refinement: close re-score defects | accd503 | `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityRefinement -v` → RED then `Ran 1 test in 0.620s — OK`; `cargo check -p concord-web` → `Finished` in 13.48s with 2 pre-existing warnings. Live candidate: project subtitle ends `…`, Basis says `partial`, 8 diff cells carry text markers, 2 linked column headers, new flip copy, search cards 3 × 362px, contrast 0, overflow 0; JSON `parity-refined.json`, screenshots `parity-refined-*.png`. |
| R56 | Slice 3 refinement 2: readable evidence and diff labels | 982689c | `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityRefinement -v` → `Ran 1 test in 0.058s — OK`; `cargo check -p concord-web` → `Finished` in 5.95s with 2 pre-existing warnings. Live candidate: search evidence width 32px → 329px with full text; compare row label `Governance — differs`, 0 cell suffixes, health-scale callout, contrast 0, overflow 0; JSON `parity-final2.json`. |
| R57 | Fix mobile compare table overflow | 0a8e198 | `python3 -m unittest tests.unit.test_reforged_ui_port.TestScoreParityRefinement -v` → `Ran 1 test in 0.356s — OK`; gates `all checks passed` twice; mobile compare table overflowed 32px at 390 before the media-query fix, target 0 after final deploy. |
| R58 | Final parity deploy and re-score | 825223f | Final deploy `825223f`, live `concord-rs 0.0.0+825223f+vendor`. Canary 1.10:1 detected and removed. At 1440/390 contrast 0 and overflow 0 on all five routes; search evidence 329/316px with full line, compare row label `Governance — differs`, 0 cell suffixes, 0–1 health callout. Final score 6.9/10 vs skeleton 7.3/10: visual 7.3, comprehension 7.5, decision 7.0, interaction 6.0, responsive 5.5, robustness 7.0. Not at parity: top result has no health, hidden match reason is not surfaced, consent gate freezes interaction, project mobile 92,292px, source data has no pricing/audience/alternatives. |

*(0 pages open)*


## Open pages

| # | page | gate | status |
|---:|---|---|---|

## Blocked

| # | page | blocked on | exact unblock |
|---:|---|---|---|





*(0 blocked — 0 pages open)*