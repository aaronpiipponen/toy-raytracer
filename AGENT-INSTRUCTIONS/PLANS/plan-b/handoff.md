# Orchestrator handoff

## Next action

Z1r is active and the pair is closed. Run its closing survey: dispatch four independent read-only
`ops-scout`s (one per area) in parallel, then one cross-checking `ops-scout`, then write
`AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-2026-12-08.md` from the saved returns,
render the fixed scene, and present the note to the user for acceptance. Do not fix findings.

## Current state

B1-B3 done at `345084d`; Z1r active, Z1 not applicable, UT ready. The pair
plan-a-A2+plan-b-Z1 is resolved: shared design at
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-Z1.md`; plan-a implements `A2g` (glass plus the
converged record) on its branch; plan-b does no shared-code change. The merged record is
`HitRecord { t, point, normal, front_face, u, v, material }` with one seven-argument
`HitRecord::new`; glass reads `front_face` and the ray-facing `normal`. The release takes plan-a's
`hittable.rs`/`sphere.rs` and materialises plan-b's plane/triangle; the triangle keeps a blue
Lambertian.

## Learned rules

- Autonomous mode is enabled for this session: settle small, easily undoable, behavior-neutral
  decisions and record them in `autonomous-decisions.md`; ask the user only for product decisions,
  acceptance and plan closure.
- Never start a shadow session.
- An edit under `AGENT-INSTRUCTIONS/` outside `PLANS/` is held until the editing child loads the
  `my-workflow` skill; tell the child explicitly when its phase includes one.
- The closing survey runs as: one independent read-only `ops-scout` per area in parallel, then one
  independent read-only `ops-scout` cross-checking every finding, then the orchestrator writes the
  dated note in `findings/`. Findings go to the user; none are fixed in the survey phase.
- On `HOLD ARMED`, make the held phase's `phase_subagent` call even though it will refuse; then start
  nothing else and end the turn until the coordinator or partner resumes me.
- In a pair I lead, I write the shared design under `PLANS/shared/<pair>.md`, one advancer writes both
  resolution phases, I accept both, then `channel_close`; the partner writes no phase file.
