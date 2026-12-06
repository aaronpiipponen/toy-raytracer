# Orchestrator handoff

## Next action

B3 is accepted and its implementer is running. Await the implementer's verification receipt, then
advance B3 with a fresh `phase-advancer` in `REVIEW AND ADVANCE` mode, which should detail the final
Z1 closing survey.

## Current state

B1 and B2 are done. B3 (`phases/B3-bounding-boxes.md`) passed the orchestrator acceptance check and
its implementer started on branch `plan-b`. Z1 (closing survey plus user acceptance) remains planned.
`AGENT-INSTRUCTIONS/LOCAL/project.md` gains `aabb.rs` in B3; the user may want `/workflow-reload`
afterwards, never a blocker.

## Learned rules

- Autonomous mode is on for this run; routine, easily undone decisions are the orchestrator's and go
  in `autonomous-decisions.md`.
- Correct a stale `full-plan.md` statement directly instead of listing it.
- The local repository map edit means the user may want `/workflow-reload`; mention at handover,
  never a blocker.
