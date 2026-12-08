# Orchestrator handoff

## Next action

Make the held `phase_subagent` call for A2 (`phase: A2`) so the coordinator's refusal records the
stop, then follow the COORDINATOR HOLD message and wait for the pair channel
(`plan-a-A2+plan-c-C3`) to open. Do not detail A2 until the shared design is written.

## Current state

A1 is `done` (frozen contract in `phases/done/A1-diffuse-and-metal-materials.md`, tested head
`0fb7868`). A2 is `planned`, not promoted, not detailed: it waits on the coordinator settlement of
the `src/main.rs` render/seeded-generator/`to_byte` seam shared with plan-c's C3 (plan-a leads) and
on the face-side/normal shape plan-b's B1 may rewrite. `docs-pass.md` holds one release item; the
plan's user-test phase is part of this run; no shadow session starts.

## Learned rules

- Autonomous mode is enabled for the routine serial loop: settle only small, easily undoable,
  behavior-neutral choices and record each in `autonomous-decisions.md`; ask the user only for
  product decisions, acceptance and closure.
- Never start a shadow session.
- The user-test phase is part of the run: start the user-story writer when reached and wait for its
  completion message; the user runs `/user-test`.
- Coordinator hold: pair `plan-a-A2+plan-c-C3`, plan-a leads. Make the A2 `phase_subagent` call even
  though it is held; its refusal records the stop and the channel opens once both plans did. A2 must
  also keep reading the outward normal on the hit record that plan-b's B1 may rewrite; raise that at
  the channel, do not settle it alone.
