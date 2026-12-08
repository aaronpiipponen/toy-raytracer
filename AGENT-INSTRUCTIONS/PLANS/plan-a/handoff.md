# Orchestrator handoff

## Next action

Start a fresh `phase-advancer` in `DETAIL ACTIVE` mode to write the A2 phase document from current
code and the shared design. Run the acceptance check on it before the A2 implementer.

## Current state

A1 is done at `10dca72` on branch `plan-a` (compressed to `phases/done/`). A2 (glass) is active with
no phase file. Its shared hit-record shape is settled in
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`
(`front_face` + ray-facing normal on this branch; texture coordinates and `HitRecord::new` stay with
the geometry plan); the decision and its undo are in `autonomous-decisions.md`; `full-plan.md`,
`scope.md` and A1's frozen contract were brought into line. No coordinator runs this pair.
`docs-pass.md` holds one item for the release.

## Learned rules

- Autonomous mode is on for the routine loop of this run; record each in-scope decision in
  `autonomous-decisions.md` and ask only for product decisions, acceptance and plan closure.
- This run includes the user-test phase: when it is reached, start one `user-story-writer`, then
  wait for the user to run `/user-test`. Never start a shadow session.
- The geometry plan is not running beside this plan; its detailed B1 in
  `AGENT-INSTRUCTIONS/PLANS/plan-b/phases/` is the settled source for the shared hit-record shape.
