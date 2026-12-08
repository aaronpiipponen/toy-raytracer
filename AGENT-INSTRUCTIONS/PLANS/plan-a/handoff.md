# Orchestrator handoff

## Next action

Spawn one fresh `phase-advancer` in `DETAIL RESOLUTION` mode for pair `plan-a-A2+plan-c-C3`, to
write `phases/A3r-samples-per-pixel.md` (plan-a) and plan-c's `C3r-progress-line.md`. Then run the
orchestrator acceptance check on both and call `channel_close`.

## Current state

A1 is `done` (tested head `0fb7868`). The main.rs overlap with plan-c's C3 is settled:
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-c-C3.md` holds the agreed merged render seam (plan-c's
`render(width,height,samples)` + plan-a's bounce loop/gamma/seeded `Rng`, one stream per sample,
`pub(crate) to_byte`, bare `mod rng;`, centre-pixel test deleted at release). plan-a's seam work in
this pair is its samples phase, written as A3r. A2 (glass) touches none of that seam and is separately
blocked on the plan-b hit-record shape (plan-b B1 is landed: `normal` faces the ray, `front_face`
added), which must be settled with plan-b before A2 is detailed. `docs-pass.md` holds one release
item. The plan's user-test phase is part of this run; no shadow session starts.

## Learned rules

- Autonomous mode is enabled for the routine serial loop: settle only small, easily undoable,
  behavior-neutral choices and record each in `autonomous-decisions.md`; ask the user only for
  product decisions, acceptance and closure.
- Never start a shadow session.
- The user-test phase is part of the run: start the user-story writer when reached and wait for its
  completion message; the user runs `/user-test`.
- Parallel pair `plan-a-A2+plan-c-C3`: plan-a leads. Settled. plan-c implements C3 unchanged; release
  deletes the centre-pixel test and adds gamma 2 to `to_byte`'s doc comment.
- A2 cannot be detailed until the hit-record shape is settled with plan-b; run the samples phase
  first rather than stall. Do not add `front_face` or any face-side field to plan-a's branch without
  that settlement.
