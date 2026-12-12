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

- [x] **Verify the existing native request without capture size overrides.** src/main.rs
  already requests a resizable 1920x1080 window and still applies the saved fullscreen
  preference. On this 1920x1080 display, a hidden capture with
  OCCUPATIONAL_HAZARD_WINDOW_WIDTH and _HEIGHT unset logged a Macroquad/Win32 client
  of 1920x1061 and outer window 1936x1100 at (0,0). The exported ui_shared_settings.png,
  ui_large_text.png, and ui_gameplay.png are 1904x1022 by their PNG headers. These
  measurements disagree; the capture images, which were visually reviewed, are the
  rendered bounds to use for the screenshots. The prior 1280x720 Settings capture
  came from the project wrapper's default dimensions, not a new window-size override.
- [ ] **Resolve the native-window/framebuffer measurement discrepancy before claiming
  1920x1080 is visible as a decorated client area.** Do not force an oversized window,
  change the fullscreen default, or alter desktop settings. Settings and gameplay are
  contained in the 1904x1022 captures. Code review confirms the title Settings button
  and in-game toolkit Settings entry/return remain wired; actual click/apply/cancel
  navigation and pointer hit alignment were not manually exercised in the hidden run.
  tests/headquarters_scene.rs does not cover this desktop size or pixel-click input.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Headquarters** (`src/ui/headquarters.rs`, `src/ui/headquarters/scene.rs`, `src/ui/headquarters/chrome.rs`, `src/ui/headquarters/phone.rs`).
  Keep the cutaway and direct room access. Remove extra banner backing and defer
  routine status prose to the ledger. Keep due returns and Advance Day clear of
  room targets. Check phone and landscape with a blocked trial.

- [ ] **Commission and party** (`src/ui/headquarters/commissions.rs`, `src/ui/headquarters/planning.rs`, `src/ui/headquarters/preparation.rs`, `src/ui/headquarters/quest.rs`).
  Remove repeated offer headers and nested preparation rules. Show terms, party
  readiness, cost and risk together with dispatch. Expand individual
  qualifications on tap. Test incomplete team and unavailable facility.

### P2

- [ ] **Dossier and management** (`src/ui/dossier.rs`, `src/ui/headquarters/management.rs`).
  Drop duplicate roster plates and defer career history. Give the selected worker
  and promotion requirement room beside the action. Check long names and blocked
  promotion.

- [ ] **Journeys, returns and month end** (`src/ui/headquarters/returns.rs`, `src/ui/day.rs`, `src/ui/month.rs`).
  Merge repeated journey counts with the active tab. Remove empty report bands and
  expand past trips on demand. Keep arrival day, unresolved consequences and
  acknowledgement prominent. Check zero and simultaneous returns.

### P3

- [ ] **Title, ledger and Help** (`src/ui/title.rs`, `src/ui/help.rs`, `src/ui.rs`).
  Keep the illustrated guild and start choice. Trim repeated introductory lines
  and internal menu rules. Keep Save and return discoverable. Check first entry
  and help dismissal.
