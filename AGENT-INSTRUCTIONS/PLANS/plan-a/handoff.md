# Orchestrator handoff

## Next action

Give the A2 receipt to a fresh `phase-advancer` in `REVIEW AND ADVANCE` mode. When it returns, run
the acceptance check on A3's detail before its implementer.

## Current state

A1 done at `10dca72`; A2 implemented and verified at `ec4c5d1` on branch `plan-a`, receipt in the
advancer handoff. A2 added `Dielectric` (Snell, TIR, Schlick), `HitRecord.front_face` with a
ray-facing normal in `Sphere::hit`, and one glass sphere at `(-0.85, -0.25, -1.3)` radius 0.25; 3
tests added, 1 adapted. The shared face-side shape is settled in
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`, with the decision and its undo in
`autonomous-decisions.md`. Next planned phase is A3 (samples per pixel), which depends only on A1.
`docs-pass.md` holds one item for the release.

## Learned rules

- Autonomous mode is on for the routine loop of this run; record each in-scope decision in
  `autonomous-decisions.md` and ask only for product decisions, acceptance and plan closure.
- This run includes the user-test phase: when it is reached, start one `user-story-writer`, then
  wait for the user to run `/user-test`. Never start a shadow session.
- The geometry plan is not running beside this plan; its detailed B1 in
  `AGENT-INSTRUCTIONS/PLANS/plan-b/phases/` is the settled source for the shared hit-record shape.
