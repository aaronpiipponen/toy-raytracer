# Orchestrator handoff

## Next action

Wait for the A2 implementer, then spawn a fresh advancer with `REVIEW AND ADVANCE`. If the plan is
then complete, run the closing survey (`SV`) via the `cleanup` skill.

## Current state

Autonomous mode is on; the session is linked to the coordinator. A1 and A3 are done at `96c6b55`.
The face-side settlement is in `PLANS/shared/plan-a-plan-b.md` (D2). A2 passed the orchestrator
acceptance check and its implementer is running. `docs-pass.md` holds one item for the release.

## Learned rules

- Take routine in-scope decisions yourself and record each in `autonomous-decisions.md`; ask the
  user only for product decisions, acceptance and plan closure, one question with a recommendation.
- Never start a shadow session.
