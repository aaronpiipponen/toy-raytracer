# Orchestrator handoff

## Next action

Wait for the A3 `REVIEW AND ADVANCE` advancer result. If A3 closes, the implementation part of the
plan is done and cleanup begins: load the `cleanup` skill and start the `SV` closing survey.

## Current state

A1 and A2 are `done`. A3 is implemented and tested at `c55141a`; a fresh advancer is reviewing and
advancing it. No user test (`UT`) row exists, so cleanup is `SV` then `REL`.
`docs-pass.md` holds one item for the release.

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
