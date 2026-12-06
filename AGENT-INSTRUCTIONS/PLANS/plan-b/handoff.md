# Orchestrator handoff

## Next action

Start B1's implementer with `phase_subagent B1`. The orchestrator acceptance check of
`phases/B1-face-side-and-texture-coordinates.md` passed; the phase is standard product work, test
budget respected (2 new test functions, 1 adapted, cap 3).

## Current state

The plan is scoped. B1 is `active`, detailed in
`phases/B1-face-side-and-texture-coordinates.md` and accepted. No code is implemented yet.
B2 and B3 are scoped, Z1 is the closing survey. `full-plan.md` Z1 note path corrected to the
plan's `findings/`.

## Learned rules

- Coordinator hold pair `plan-a-A2+plan-b-B2`: B2 of plan-b is held while plan-a's A2 is; plan-b
  leads the settlement. Still make the B2 `phase_subagent` call when the loop reaches it even though
  it is held: the refusal records the stop, the channel opens once both plans stop, and then the
  shared design (`PLANS/shared/plan-a-A2+plan-b-B2.md`), the resolution phases `B2r`/`A2r`, and a
  fresh detail of B2 follow. Never retry or start another phase after the refusal.
