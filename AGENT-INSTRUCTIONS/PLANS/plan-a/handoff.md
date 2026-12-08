# Orchestrator handoff

## Next action

The suite is ready. Wait for the user to run `/user-test` and hand over the merged report
`user-stories/report.md` with their approved problems. Then add a remediation phase per approved
non-interactive problem, or mark `UT` done with no remediation if there are none. Never close or
archive the plan; the release closes it.

## Current state

All implementation phases are done on branch `plan-a`: A1 `10dca72`, A2 `ec4c5d1`, A3 `d4648c7`;
Z1 closed after the user accepted the closing survey and the rendered image, with the accepted
recommendation to leave the survey findings unfixed. The survey note is
`findings/materials-survey-2026-12-08.md`. The user-story suite is written and corrected against the
real `d4648c7` image under `user-stories/` (three CLI-only story pairs); the seed's
`AGENT-INSTRUCTIONS/LOCAL/user-test.json` allows `cargo test`, `cargo build` and
`cargo run --release`, no locks. `docs-pass.md` holds the `src/vec3.rs:21` item.

Cross-plan conflict for the release: plan-c's detailed C1 also adds a sample count to `render` but
averages identical, non-jittered rays and says not to add jitter or a scattering call. The merged
code must keep this plan's jittered loop and have C1 only pass samples through.

## Learned rules

- Autonomous mode is on for the routine loop of this run; record each in-scope decision in
  `autonomous-decisions.md` and ask only for product decisions, acceptance and plan closure.
- This run includes the user-test phase: when it is reached, start one `user-story-writer`, then
  wait for the user to run `/user-test`. Never start a shadow session.
- The geometry plan is not running beside this plan; its detailed B1 in
  `AGENT-INSTRUCTIONS/PLANS/plan-b/phases/` is the settled source for the shared hit-record shape.
- The output plan's C1 was detailed against the pre-materials tree and duplicates this plan's
  sampling; it must not overwrite the jittered `render` at the release.
