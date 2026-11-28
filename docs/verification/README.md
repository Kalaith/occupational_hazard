# Verification record

The current cutaway implementation is documented in [cutaway_comparison.md](cutaway_comparison.md), with per-goal status in [the requirement ledger](../cutaway_requirement_ledger.md).

`ui_*.png` captures show the delivered UI. The captures refreshed on 2026-09-20
use deterministic fixtures at 390×844 portrait, 844×390 short landscape,
1024×768 tablet and 1280×720 desktop sizes. They cover overview, planning,
readiness, review, tutorial guidance, commissions and dense journey/report
lists; `dense_*` fixtures contain three active journeys and three report rows.
Earlier captures remain historical evidence. The prior published-browser
interaction record is in [published_input_pass_2026-09-14.md](published_input_pass_2026-09-14.md).

On 2026-09-20, a no-argument publisher attempt was blocked by a missing workspace
member. The capture evidence from that date used a standalone validation copy;
it did not establish that revision's browser deployment or native touch input.
See the comparison document and dated input record for the historical scope.

## Current checkout check — 2026-11-29

The actual checkout is a member of both the installed shared workspace and its
canonical workspace manifest. `cargo metadata --no-deps --format-version 1`
includes `occupational_hazard`, and `..\rust_management\cargo.ps1 check --locked`
passed against this checkout. The previous missing-member error is therefore not
a current blocker to this check; this does not establish that publishing succeeds.

The completed fullscreen and cutaway evidence remains historical. This check did
not publish, capture screens, exercise gameplay or test physical touch. The
[outstanding agent tasks](../../TODO.md) track current interaction and layout
review; the current requested display scope is 1920×1080. Publishing is a
separate, explicitly authorized action, not a gate on each local slice.
