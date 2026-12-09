# Orchestrator handoff

## Next action

Wait for A2's `DETAIL ACTIVE` advancer result, then run the acceptance check on
`phases/A2-glass.md` and start A2's implementer.

## Current state

A1 is `done` and compressed to `phases/done/A1-diffuse-and-metal-materials.md` at `3d03316`. A2 is
being detailed against the current outward-normal `HitRecord` (no coordinator exists; the release
reconciles with plan-b's face side, recorded in `autonomous-decisions.md`). A3 remains `planned`. No
user test (`UT`) row exists, so cleanup is `SV` then `REL`. `docs-pass.md` holds one item for the
release.

## Learned rules

- A phase's repository-map step must name the `my-workflow` skill (the workspace's held-edit skill),
  never an `agent-instructions` skill.
- Commits in this worktree touch only `src/`: `AGENT-INSTRUCTIONS/` is ignored and belongs to the
  workflow.
- Do not tell an implementer to import the `Material` trait in `main.rs`: calling a `dyn Material`
  method needs no trait import and `clippy -D warnings` rejects it as unused.
- With no coordinator, plan-level "settle through the coordinator" preconditions are decided by the
  orchestrator and recorded in `autonomous-decisions.md`; a waiting advancer is resumed with that
  decision rather than left blocked.
