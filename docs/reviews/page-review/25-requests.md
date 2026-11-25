# Page review 25 — `/projects/concord/requests`

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.
Baseline: `/home/alvaro/site-audits/concord-2026-11-20/findings.md`, row 25.

## Evidence

- Screenshots: `25-requests-1440.png`, `25-requests-390.png` (before) and
  `25-requests-candidate-1440.png`, `25-requests-candidate-390.png` (injected candidate), all in this directory.
- Live DOM at both widths: title `🐴 concord: Requests — Concord` (30 chars);
  main 230 chars; clipboard icon, `No requests here` and one explanatory
  sentence; **0 h1/h2/h3 elements in main**; 0 actions; document overflow 0.
  The eye pass called the empty state "properly headed", but the DOM shows the
  apparent heading is a `<p class="empty-state-title">`, not a heading element.
- `requests-index.js` draws the empty state with `el("p", ... "No requests
  here")`, so a semantic page title never existed.

## Verdict: BAD

- GOOD — honest empty state with an icon, a short title and a sentence teaching
  what a request is; 0 overflow at both widths.
- BAD — no heading element anywhere in main (0 h1/h2/h3). Cost to change now: 20 minutes.
- BAD — no create-request CTA for a signed-in visitor; cost: half a day including
  an auth-aware form; NOT LANDED — needs an owner decision about who may post.
- UGLY — trailing whitespace below the empty state (document height 1240/1488px
  with 230 chars of content); cost: half a day including a shell change; NOT LANDED.
- SUGGESTION — promote the empty-state title to a heading too; product copy;
  NOT LANDED — one h1 is enough for this row.

## Landed change

Render `<h1 class="page-title">Requests</h1>` in the Rust handler, immediately
before `#requests-root`. It lives outside the mount so `requests-index.js`'s
`replaceChildren` cannot remove it. No JS, empty-state copy, data or CSS changed.

Decision recorded: fix the missing page heading, not the empty-state title —
the latter is drawn by JS on every state and would change the filled view too.

Candidate DOM injected into the live page, before → after:

| width | h1 count | h1 height | empty-state y | main text | overflow |
|---|---|---|---|---|---|
| 1440 | 0 → 1 (`Requests`) | 34px | 174→207px | 230→239 chars | 0 → 0 |
| 390 | 0 → 1 (`Requests`) | 34px | 382→416px | 230→239 chars | 0 → 0 |

Gate, RED before and GREEN after (one mount-guard string was corrected from
`id="requests-root"` to the builder's `"requests-root"` tuple):

```
python3 -m unittest tests.unit.test_page_review_requests -v
# RED:  2 tests, 1 FAILED and 1 ERROR (h1 absent)
# GREEN: Ran 2 tests in 0.043s — OK
```

Build/deploy deliberately not run: Rust changed, this host cannot compile the
project (glibc mismatch); live site still serves `065e0a9`. Compile on
thinkcentre before any deploy.

Commit: 729020c (see the Done entry in `docs/plans/page-review-ledger.md`).
