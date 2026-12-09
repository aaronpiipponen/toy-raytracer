# Orchestrator handoff

## Next action

Wait for the A2 `REVIEW AND ADVANCE` advancer result, then run the acceptance check on A3's detail
and start A3's implementer.

## Current state

A1 is `done` at `3d03316`. A2 is implemented and tested at `e132750`; a fresh advancer is reviewing
and advancing it. A3 remains `planned`. No user test (`UT`) row exists, so cleanup is `SV` then
`REL`. `docs-pass.md` holds one item for the release. The A2/plan-b face-side reconciliation is a
release carry-over. A `/workflow-reload` may be worth running later because the repository map in
`AGENT-INSTRUCTIONS/LOCAL/project.md` changed; it does not block this run.

## Learned rules

- A phase's repository-map step must name the `my-workflow` skill (the workspace's held-edit skill),
  never an `agent-instructions` skill.
- Commits in this worktree touch only `src/`: `AGENT-INSTRUCTIONS/` is ignored and belongs to the
  workflow.
- Do not tell an implementer to import the `Material` trait in `main.rs`: calling a `dyn Material`
  method needs no trait import and `clippy -D warnings` rejects it as unused.
- With no coordinator, plan-level "settle through the coordinator" preconditions are decided by the
  orchestrator and recorded in `autonomous-decisions.md`; a waiting advancer is resumed with that
  decision rather than left blocked. Stale plan wording is then corrected in place.
