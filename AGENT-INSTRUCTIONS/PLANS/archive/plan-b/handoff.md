# Orchestrator handoff

## Next action

No implementation remains. The plan is complete and awaits the user's release run, which merges the
plan branches, applies the shared-design merge steps and closes the plan. Do not archive or close it
here.

## Current state

Every row is `done` or `not applicable`: B1, B2r, B3, Z1 (user-accepted), UT and R1. Branch `plan-b`
is clean at `267a1ac`. The release must apply
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A1+plan-b-B2.md`: the union hit record with material, the
material argument on `Plane`/`Triangle` and the scene's triangle, and A2's `front_face` change. No
docs deferrals were recorded for this plan.

## Learned rules

- The user enabled autonomous mode for the routine loop: settle small, easily undoable,
  behavior-neutral choices and record them in `autonomous-decisions.md`; product and closure
  decisions stay with the user.
- This run includes the user-test phase: start the user-story writer when `UT` is reached, then the
  user runs `/user-test`. Never start a shadow session.
- The rendered-image gate is run for B1 even though the render loop is untouched, because the hit
  normal's facing changes and the image must stay byte-identical.
- Coordinator hold armed for pair plan-a-A1+plan-b-B2: plan-b leads. B1 may finish normally, but
  when the loop reaches B2's implementer, make the `phase_subagent` call anyway; the expected
  `COORDINATOR HOLD` refusal records the stop, then wait for the coordinator. Do not retry or route
  around it.
