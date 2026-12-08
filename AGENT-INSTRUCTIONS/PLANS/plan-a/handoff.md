# Orchestrator handoff

## Next action

Make the held `phase_subagent` call for A2 (`phase: A2`) so the coordinator's refusal records the
stop and the `plan-a-A2+plan-b-Z1` channel can open (plan-b leads). In parallel, a fresh advancer
must `REVIEW AND ADVANCE` A2r (receipt at tested head `d096b3f`, base `0fb7868`).

## Current state

A1 is `done`. A2r is implemented and verified at `d096b3f` (8 tests pass, fast gate green, rendered
image shows smooth edges, two renders identical) and awaits its advancer. A pair `plan-a-A2+plan-c-C3`
is settled and closed (`PLANS/shared/plan-a-A2+plan-c-C3.md`). A second pair
`plan-a-A2+plan-b-Z1` is armed: plan-b leads because its `HitRecord`/`Sphere::hit` shape is landed;
A2 (glass) is the held phase and must not start. A3 becomes `not applicable` once A2r is advanced.
`docs-pass.md` holds one release item. The plan's user-test phase is part of this run; no shadow
session starts.

## Learned rules

- Autonomous mode is enabled for the routine serial loop: settle only small, easily undoable,
  behavior-neutral choices and record each in `autonomous-decisions.md`; ask the user only for
  product decisions, acceptance and closure.
- Never start a shadow session.
- The user-test phase is part of the run: start the user-story writer when reached and wait for its
  completion message; the user runs `/user-test`.
- Parallel pair `plan-a-A2+plan-c-C3`: settled and closed; release deletes the centre-pixel test and
  adds gamma 2 to `to_byte`'s doc comment.
- A phase-resolution file must use `<held id>r`: plan-a's A2r carries the samples seam work.
- Second pair `plan-a-A2+plan-b-Z1`: plan-b leads, plan-a is the partner. Answer CHANNEL messages
  from this plan's knowledge, never write the resolution phase, start nothing new until RESOLVED
  arrives, and reply `USER DECISION PENDING` for anything only the user can settle.
- Never add `front_face`/`u`/`v` or a face-side field to plan-a's branch outside a coordinator
  resolution; the merged record's `normal` semantics come from plan-b's landed shape.
