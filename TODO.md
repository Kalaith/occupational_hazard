# Occupational Hazard TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Finish the current demo's automated interaction review.** Exercise New/Continue ->
  assignments/scouting -> Dispatch -> idle-day warning -> returns -> recovery/trial/promotion ->
  day-30 review -> sandbox/restart -> save/reload using agent input. Fix reproduced double-day
  advancement, lost reports, or modal leakage.

- [ ] **P1 — Verify dense and enlarged-text layouts around breakpoints.** Check widths 650/900 and
  heights 500/700, plus the README's desktop/tablet/portrait/short-landscape sizes in `src/ui/` and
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

- [ ] **P2 — Refresh the verification register.** Remove the obsolete
  missing-workspace-member/publish blocker from current engineering instructions after checking the
  checkout, record current local evidence, and retain completed fullscreen/UI work without reopening
  it.
