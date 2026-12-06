# Orchestrator handoff

## Next action

Make the B2 `phase_subagent` call; it is expected to be refused with COORDINATOR HOLD
(`plan-a-A2+plan-b-B2`). On refusal, stop and end the turn; the coordinator/partner message resumes.

## Current state

B1 is `done` (`done/B1-face-side-and-texture-coordinates.md`, tested head `cc1abf2`). B2 is
`active`, detailed in `phases/B2-planes-and-triangles.md`, addressed by my acceptance check: test
budget 3 new functions (the cap, no adaptations), plane/triangle maths and expected test values
verified by hand, scene triangle placement verified against the camera (columns ~133-159, rows
~30-59), no docs change beyond the `AGENT-INSTRUCTIONS/LOCAL/project.md` repository map, rendered
image is the phase's agent-run acceptance. B2's spec assumes the coordinator settlement may re-detail
it. B3 and Z1 are scoped.

## Learned rules

- Coordinator hold pair `plan-a-A2+plan-b-B2`: B2 of plan-b is held while plan-a's A2 is; plan-b
  leads the settlement because B1's hit record is landed. Make the B2 `phase_subagent` call even
  though it is held: the refusal records the stop, the channel opens once both plans stop, then the
  shared design (`PLANS/shared/plan-a-A2+plan-b-B2.md`), both resolution phases (`B2r`/`A2r`) and a
  fresh detail of B2 follow. Never retry or start another phase after the refusal.
