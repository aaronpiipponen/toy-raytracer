# Orchestrator handoff

## Next action

Start B3's implementer with `phase_subagent B3`. B3 passed the orchestrator acceptance check. After
starting, send the child one note: the `AGENT-INSTRUCTIONS/LOCAL/project.md` repository-map edit is
a held edit, so it must load the `my-workflow` skill first. After B3's advancer returns, the next
unit is Z1 (closing survey), which the orchestrator runs itself with `ops-scout`s; no implementer.
If a coordinator hold refuses a start, stop and end the turn.

## Current state

B1 and B2 done. B3 detailed at `phases/B3-bounding-boxes.md` and active: `src/aabb.rs`, a
`bounding_box` trait method defaulting to no box, `Sphere`/`Triangle` override, `HittableList` box
pre-test, two carried-over doc comments. Test budget: 3 new functions. No user decision open. The
session is linked to the coordinator; plan-c and plan-a overlap on `src/main.rs`, plan-a on
`src/hittable.rs` and `src/sphere.rs`. `AGENT-INSTRUCTIONS/LOCAL/project.md` is shared live with
plan-a, which already added `material.rs` to the same map line.

I fixed a stale statement in `full-plan.md`: the Z1 survey note belongs in `findings/`, not
`benchmarks/`.

## Learned rules

- Autonomous mode is enabled for this session: settle small, easily undoable, behavior-neutral
  decisions and record them in `autonomous-decisions.md`; ask the user only for product decisions,
  acceptance and plan closure.
- Never start a shadow session.
- An edit under `AGENT-INSTRUCTIONS/` outside `PLANS/` is held until the editing child loads the
  `my-workflow` skill; tell the child explicitly when its phase includes one.
