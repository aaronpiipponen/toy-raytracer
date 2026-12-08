# Orchestrator handoff

## Next action

A coordinator hold is armed on Z1 in pair plan-a-A2+plan-b-Z1. The `phase_subagent Z1` call was made
to record the stop and was refused with `COORDINATOR HOLD`. Do not start or advance anything until
the coordinator or the partner orchestrator resumes me. On resumption: continue Z1's closing survey
(four area scouts already dispatched, then one cross-checker, then the note), then the user test.

## Current state

B1, B2 and B3 are done and verified at head `345084d`. Z1 is active and detailed at
`phases/Z1-closing-survey-and-user-acceptance.md`. The survey's four area scouts were dispatched and
are returning; the final render passed (`P3`/`200 100`, triangle pixel `127 127 255`, sky pixel
`192 217 255`, valid 200x100 PNG) and temp files were removed. The worktree is clean.

The hold: plan-b's Z1 overlaps plan-a's A2 because both rewrite `HitRecord` and `Sphere::hit`; a test
merge conflicts in `src/hittable.rs`, `src/sphere.rs` and `src/main.rs`. Plan-b leads because its
record shape (B1) is implemented and fixed, while A2's glass is still planned; A2 adapts to plan-b's
ray-facing normal and `HitRecord::new` contract.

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
- On `HOLD ARMED`, make the held phase's `phase_subagent` call even though it will refuse; then start
  nothing else and end the turn until the coordinator or partner resumes me.
