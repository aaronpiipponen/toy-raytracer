# Orchestrator handoff

## Next action

Spawn a fresh `phase-advancer` in `REVIEW AND ADVANCE` mode for A1 with the receipt from tested
head `0fb7868` (base `e180476`).

## Current state

A1 is implemented and verified through `0fb7868` on branch `plan-a`; the advancer has not yet judged
or advanced it. A coordinator hold is armed on A2 (pair `plan-a-A2+plan-c-C3`, where plan-a leads):
the `src/main.rs` render/seeded-generator/`to_byte` seam shared with plan-c's C3 must be settled
before A2's implementer starts. A1 itself is not held. `docs-pass.md` holds one release item; the
plan's user-test phase is part of this run; no shadow session starts.

## Learned rules

- Autonomous mode is enabled for the routine serial loop: settle only small, easily undoable,
  behavior-neutral choices and record each in `autonomous-decisions.md`; ask the user only for
  product decisions, acceptance and closure.
- Never start a shadow session.
- The user-test phase is part of the run: start the user-story writer when reached and wait for its
  completion message; the user runs `/user-test`.
- Coordinator hold: pair `plan-a-A2+plan-c-C3`, plan-a leads. Reach A2's implementer start with the
  `phase_subagent` call even though it is held; the refusal records the stop, then follow the
  COORDINATOR HOLD message. A2 must also keep reading the outward normal on the hit record that
  plan-b's B1 may rewrite; raise that at the channel, do not settle it alone.
