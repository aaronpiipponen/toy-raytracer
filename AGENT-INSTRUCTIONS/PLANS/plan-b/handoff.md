# Orchestrator handoff

## Next action

The shared design for pair plan-a-A2+plan-b-Z1 is written at
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-Z1.md`. A fresh `phase-advancer` in
`DETAIL RESOLUTION` mode is writing plan-b's `phases/Z1r-*.md` and plan-a's `phases/A2g-glass.md`.
When it returns, run the orchestrator acceptance check on both resolution phase files; if both pass,
`channel_close` with the partner's resolution file, then continue with plan-b's Z1r survey. If a
coordinator hold refuses a start, stop and end the turn.

## Current state

B1-B3 done at `345084d`. The plan is held on Z1 by the pair overlap with plan-a A2 (glass) over
`HitRecord` and `Sphere::hit`. Settlement: plan-b's ray-facing normal + `front_face` + (u,v) is
authoritative; the merged record also carries plan-a's `Rc<dyn Material>`; one seven-argument
`HitRecord::new` owns the flip; glass reads `front_face` and the ray-facing `normal`. plan-b does no
shared-code change; plan-a's `A2g` converges its branch and adds glass. The release takes plan-a's
`hittable.rs`/`sphere.rs` and materialises plan-b's plane/triangle.

The closing survey's four area scouts already returned (areas 1-3 clean; area 4 found: stale
`project.md` map union that names `material.rs` absent on this branch, a contradictory requirement-10
sentence, a surviving plan-reference comment in `src/main.rs:9`, and test-coverage gaps for culling,
zero-extent slabs, triangle two-sidedness, plane misses and front/back (u,v) equality). They are not
yet saved in a note; the cross-checker and the note still run under Z1r.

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
