# Page review 38 — `/projects/concord/settings` with a session

Date: 2026-11-25. Live target: https://concord.polarisocial.xyz, served version `concord-rs 0.0.0+065e0a9+vendor`.

## Evidence

- Screenshots: `38-settings-signed-in-1440.png`, `38-settings-signed-in-390.png`, in this directory.
- Live DOM at both widths, with a client-side session: title
  `🐴 concord: Settings — Concord` (30 chars), main 7,740 chars, h1
  `Settings · concord`, 34 charter fields, 8 visible action buttons
  (Reset 34px, Save charter 32px, five more 32px), Save at y=957 (1440) /
  y=804 (390), 0 document overflow.
- The page is byte-for-byte the same shape as the anonymous settings review
  (row 33): 7,740 chars, 34 fields, 39/41px inputs and 32/34px buttons.
  The signed-in token changes the header, not this stale build's form.
- Row 33 already landed the scoped 44px fix on this branch (`efed185`), and
  its guard passes from source. The live build still predates it.

## Verdict: GOOD

- GOOD — labelled charter form, current values, sticky Reset/Save with dirty
  indicator, 0 overflow at both widths; the signed-in nav renders.
- BAD — fields 39/41px and 8 buttons 32/34px. Cost: already fixed in source
  (`efed185`); unblock is a deploy, not new code.
- BAD — no membership gate is visible to this throwaway account; the live
  build offers Save charter to a non-member. Cost: API/product call;
  NOT LANDED — needs a refusal experiment and an owner decision.
- SUGGESTION — 18 charter labels still lack help text (row 33); product call.

## Landed change

None for this row; the fix exists on the branch. Exact unblock for the live
page: deploy a build containing `efed185` (or the current scoped CSS), then
re-review; owner is the concord deploy owner.

Acceptance command and gate from the existing row-33 guard:

```
python3 -m unittest tests.unit.test_page_review_settings -v
# Ran 3 tests in 0.159s — OK
```

That proves the source fix; it does NOT prove the live page is fixed.

Build/deploy deliberately not run: no code changed here; live site still
serves `065e0a9`. Compile on thinkcentre before any deploy.

Commit: 8d92fdc (Done row 38 in `docs/plans/page-review-ledger.md`).
