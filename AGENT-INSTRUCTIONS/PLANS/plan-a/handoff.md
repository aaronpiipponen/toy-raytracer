# Orchestrator handoff

## Next action

Spawn the A3r implementer with `phase_subagent` (`phase: A3r`). The orchestrator acceptance check on
`phases/A3r-samples-per-pixel.md` passed.

## Current state

A1 is `done` (tested head `0fb7868`). The pair `plan-a-A2+plan-c-C3` is settled and closed:
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-c-C3.md` holds the merged render seam. A3r (samples
per pixel, the plan-a side of that seam) is `active` and detailed; A3 is `planned` and becomes `not
applicable` once A3r passes. A2 (glass) stays `planned` and cannot be detailed until the plan-b
hit-record shape (ray-facing `normal`, `front_face`) is settled with plan-b through the coordinator;
plan-b's B1 and B2 are already landed. `docs-pass.md` holds one release item. The plan's user-test
phase is part of this run; no shadow session starts.

## Learned rules

- Autonomous mode is enabled for the routine serial loop: settle only small, easily undoable,
  behavior-neutral choices and record each in `autonomous-decisions.md`; ask the user only for
  product decisions, acceptance and closure.
- Never start a shadow session.
- The user-test phase is part of the run: start the user-story writer when reached and wait for its
  completion message; the user runs `/user-test`.
- Parallel pair `plan-a-A2+plan-c-C3`: settled and closed; plan-c implements C3r unchanged; release
  deletes the centre-pixel test and adds gamma 2 to `to_byte`'s doc comment.
- A2 is blocked on the plan-b hit-record shape. Do not add `front_face` or any face-side field to
  plan-a's branch without that settlement. Run independent phases (A3r, Z1 only after A2) meanwhile.
- The plan-a resolution phase id is A3r because A2 touches none of the settled seam.
