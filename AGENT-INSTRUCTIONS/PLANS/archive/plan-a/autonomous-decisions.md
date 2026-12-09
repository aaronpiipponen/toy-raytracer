# Autonomous decisions

Decisions taken under the user's autonomous-mode approval for the routine loop. Each one is
behavior-neutral or restores already-settled intent, stays inside the approved scope, and records how
to undo it.

## 2026-12-08 - A2 proceeds without a coordinator settlement

- **Decision:** removed the `full-plan.md` binding-rule sentence that demanded the glass face-side
  shape be settled with the geometry plan through the coordinator before A2 is detailed. The rule now
  says no other plan runs beside this one and a later face-side change in the geometry plan must
  revisit how glass derives entering and leaving. Also narrowed A2's completion checklist wording so
  the pre-existing `src/vec3.rs` plan-referencing comment (already in `docs-pass.md` for the release)
  does not falsely fail the gate. The same correction was later applied to the plan's Carry-overs
  entry, which still described the coordinator settlement.
- **Reason:** the user stated no coordinator watches this run and no other plan runs beside it, so the
  demanded settlement cannot happen. A1's frozen record has the outward normal and no front-face flag,
  and requirement 7 (face sides) belongs to the geometry plan, so A2's already-decided behavior is
  unchanged.
- **Undo:** restore the original sentences in `full-plan.md` (binding design rule and Carry-overs) and
  the broader checklist line in `phases/A2-glass.md`.
