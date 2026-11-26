# docs/plans/page-review-ledger.md — plan card

Source: `docs/plans/page-review-ledger.md`. Translated 2026-11-26 into the uniform card shape; no new work is invented. The source document remains authoritative.

## Exact file paths

Opened 2026-11-25. Scope: every page of the live site, including signed-in surfaces and a deliberate 404. This is a product/visual critique loop, not the engineering refactor: `docs/plans/refactor-roadmap.md` and `docs/GOAL_PROMPT.md` stay authoritative for code shape. The standing prompt is `docs/plans/page-review-goal-prompt.md`.
- DOM probe: `scripts/site-audit/probe.js` (copy from the `whole-site-visual-audit` skill if absent); screenshots and verdicts: `docs/reviews/page-review/<id>-<slug>.png` / `<id>-<slug>.md`.
| — | `/notifications (signed in)` live body | source fix from row 4 (`6c550cb`) renders h1 and 298-char private-inbox state; live build `065e0a9` still serves 61-char anonymous gate with a 22px link | Deploy owner: ship a build containing `6c550cb` (or current `misc.rs::notifications()`), then re-review. No new code needed on this branch. |

## Copy-pasteable code / commands

No fenced command block was recorded in the source document.

## Verification command and expected output

- Every verdict carries the measurement behind it; unknown is written UNVERIFIED, never zero, and no gate line is invented.
- A changed page carries its own targeted test and a before/after re-measurement in the same commit.
- New rows go into the table below, above the Blocked heading; a row moves to Done with its commit and one line of gate output.
| # | page | commit | gate |
| 18 | `/projects/concord/rank` — Vote / rank | 6f6b675 | `python3 -m unittest tests.unit.test_page_review_rank -v` → RED before, GREEN after; candidate DOM: gate links 19→44px, head button 38→44px, 0 cards and overflow 0 unchanged |
| # | change | commit | gate |
| # | page | gate | status |
| — | `/notifications (signed in)` live body | source fix from row 4 (`6c550cb`) renders h1 and 298-char private-inbox state; live build `065e0a9` still serves 61-char anonymous gate with a 22px link | Deploy owner: ship a build containing `6c550cb` (or current `misc.rs::notifications()`), then re-review. No new code needed on this branch. |

## RED/GREEN evidence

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
