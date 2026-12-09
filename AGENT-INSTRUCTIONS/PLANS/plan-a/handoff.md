# Orchestrator handoff

## Next action

Wait for the four survey scouts, dispatch the one cross-check scout, then write the dated survey
note and present `SV` for the user's acceptance.

## Current state

All implementation phases are `done`: A1 at `3d03316`, A2 at `e132750`, A3 at `c55141a`. The
closing survey (`SV`) is running: four area scouts followed by one cross-check. No `UT` row exists.
`REL` follows the survey. `docs-pass.md` holds one release item.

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
- Survey evidence: a receipt's rendered-image evidence is revision-bound only if produced at the
  tested head; a stale scratch-tree render does not count and the survey reruns it.
