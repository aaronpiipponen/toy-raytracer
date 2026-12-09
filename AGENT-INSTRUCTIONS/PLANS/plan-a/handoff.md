# Orchestrator handoff

## Next action

Wait for the A2 detail advancer, run its acceptance check, then start the A2 implementer.

## Current state

Autonomous mode is on; the session is linked to the coordinator. A1 and A3 are done at `96c6b55`.
The A2 face-side settlement is recorded in `PLANS/shared/plan-a-plan-b.md` (autonomous decision
D2): A2 uses the outward normal on this branch, the release merge switches glass to `front_face`.
A2 is being detailed. `docs-pass.md` holds one item for the release.

## Learned rules

- Take routine in-scope decisions yourself and record each in `autonomous-decisions.md`; ask the
  user only for product decisions, acceptance and plan closure, one question with a recommendation.
- Never start a shadow session.
