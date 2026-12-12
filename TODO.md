# Occupational Hazard TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Finish the current demo's automated interaction review.** Exercise New/Continue ->
  assignments/scouting -> Dispatch -> idle-day warning -> returns -> recovery/trial/promotion ->
  day-30 review -> sandbox/restart -> save/reload using agent input. Fix reproduced double-day
  advancement, lost reports, or modal leakage.

- [ ] **P1 — Verify dense and enlarged-text layouts.** Check 1920x1080 in `src/ui/` and
  `src/game/input.rs`. Reflow long names, dense reports, large values, and warnings rather than
  shrinking essential targets.

- [ ] **P2 — Implement the roster-management slice from Phase 3.** Follow
  `docs/playable_demo_plan.md`: add authored applicants and scheduled hiring up to six members,
  showing class, trait, fee, and capacity before purchase. Keep the existing three-class,
  Iron/Bronze demo scope.

- [ ] **P2 — Replace fixed-three-member assumptions.** Use stable adventurer IDs in saves,
  expeditions, and career records; make roster/assignment views bounded and scrollable. Preserve
  active expeditions and reject unsupported saves recoverably.

- [ ] **P2 — Add persistent dated career events.** Record recruitment, assignments, injury/recovery,
  trials, and promotion from actual resolved actions. Expose useful per-person history and include
  it in the month-end review without duplicating generic notifications.

- [ ] **P2 — Measure the expanded month's economy with existing tooling.** Compare hiring against
  infirmary, training, and preparation costs across reproducible assignment routes; retain a
  recovery path and fix unreachable objectives before adjusting prices.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The reference is 1280x720. Check for a capture override before changing startup behavior.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `shared_settings` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.
