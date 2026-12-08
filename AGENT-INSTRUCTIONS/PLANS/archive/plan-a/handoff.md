# Orchestrator handoff

## Next action

The plan's work is complete: A1, A2, A3, Z1, UT and U1 are all `done` on branch `plan-a` with the
product at `d4648c7`. Plan closure belongs to the release orchestrator; do not close or archive the
plan here. Wait for the user's direction on the release.

## Current state

All phases done. Product work: materials (matte, metal, glass), 50-bounce limit, gamma 2, 16
jittered samples per pixel, fixed seed. Closing survey accepted 2026-12-08
(`findings/materials-survey-2026-12-08.md`); its findings were left unfixed by the user's decision.
The user test ran once, failed only because the tester shell had no `cargo` on PATH, and U1 fixed the
seed's and stories' commands to `~/.cargo/bin/cargo`; all three commands pass under `/bin/sh`.
`docs-pass.md` holds the `src/vec3.rs:21` item for the release. The `my-workflow` skill advises
asking about `/workflow-reload` after the `LOCAL/` seed edit; it was not run.

Cross-plan conflict for the release: plan-c's detailed C1 also adds a sample count to `render` but
averages identical, non-jittered rays and says not to add jitter or a scattering call. The merged
code must keep this plan's jittered loop and have C1 only pass samples through.

## Learned rules

- Autonomous mode was on for the routine loop; record in-scope decisions in
  `autonomous-decisions.md` and ask only for product decisions, acceptance and plan closure.
- This run included the user-test phase: one `user-story-writer`, the user runs `/user-test`, and
  approved non-interactive problems become remediation phases. Never start a shadow session.
- The geometry plan is not running beside this plan; its detailed B1 in
  `AGENT-INSTRUCTIONS/PLANS/plan-b/phases/` is the settled source for the shared hit-record shape.
- The output plan's C1 was detailed against the pre-materials tree and duplicates this plan's
  sampling; it must not overwrite the jittered `render` at the release.
