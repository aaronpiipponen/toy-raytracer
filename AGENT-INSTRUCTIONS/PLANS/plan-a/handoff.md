# Orchestrator handoff

## Next action

Wait for the A1 `REVIEW AND ADVANCE` advancer result, then run the acceptance check on A2's detail
and start A2's implementer.

## Current state

A1 is implemented and tested at `3d03316` (`42cd756` materials, `3d03316` doc fix); its receipt is
clean and the advancer is reviewing and advancing. A2 and A3 remain `planned`. No user test (`UT`)
row exists, so cleanup is `SV` then `REL`. `docs-pass.md` holds one item for the release. Autonomous
decisions are recorded in `autonomous-decisions.md`.

## Learned rules

- A phase's repository-map step must name the `my-workflow` skill (the workspace's held-edit skill),
  never an `agent-instructions` skill.
- Commits in this worktree touch only `src/`: `AGENT-INSTRUCTIONS/` is ignored and belongs to the
  workflow.
- Do not tell an implementer to import the `Material` trait in `main.rs`: calling a `dyn Material`
  method needs no trait import and `clippy -D warnings` rejects it as unused.
