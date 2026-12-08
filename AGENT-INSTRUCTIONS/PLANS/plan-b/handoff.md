# Orchestrator handoff

## Next action

Send `REVIEW AND ADVANCE` for B3 to a fresh `phase-advancer` with the implementer receipt (tested
head `345084d`). Expect it to freeze B3 and hand off Z1. Check Z1's detail before acting: Z1 is the
closing survey, run by the orchestrator with `ops-scout`s and the note in `findings/`; it has no
implementer. If a coordinator hold refuses a start, stop and end the turn.

## Current state

B1 and B2 done. B3 implemented and verified on branch `plan-b` at `345084d` from `798c0cf`:
`src/aabb.rs` exists, `Hittable::bounding_box` defaults to no box, `Sphere`/`Triangle` report boxes,
`HittableList` pre-tests boxes, doc comments fixed, repository map names `aabb.rs`. 13 tests pass,
fast gate clean, rendered image byte-identical to the B2 image. B3's status row and compression are
the advancer's remaining step.

## Learned rules

- Autonomous mode is enabled for this session: settle small, easily undoable, behavior-neutral
  decisions and record them in `autonomous-decisions.md`; ask the user only for product decisions,
  acceptance and plan closure.
- Never start a shadow session.
- An edit under `AGENT-INSTRUCTIONS/` outside `PLANS/` is held until the editing child loads the
  `my-workflow` skill; tell the child explicitly when its phase includes one.
- The closing survey runs as: one independent read-only `ops-scout` per area in parallel, then one
  independent read-only `ops-scout` cross-checking every finding, then the orchestrator writes the
  dated note in `findings/`. Findings go to the user; none are fixed in Z1.
