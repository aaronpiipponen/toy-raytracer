# Orchestrator handoff

## Next action

Start the U1 implementer with `phase_subagent` for phase `U1`. When it returns, run its receipt
through a fresh `phase-advancer` in `REVIEW AND ADVANCE` mode, then mark `UT` done and report the
plan complete; the release closes it.

## Current state

A1 `10dca72`, A2 `ec4c5d1`, A3 `d4648c7`, Z1 accepted and done. The user ran `/user-test`; its merged
report `user-stories/report.md` has one problem (P1): the tester shell has no `cargo` on PATH, so all
six story runs exited 127 before any observation. The user approved P1 as real and non-interactive and
asked for one remediation phase. `U1` is the sole active phase, detailed in
`phases/U1-user-test-command-path.md` and accepted by my check: it changes the seed's three `cli`
entries and the seven command lines in the story steps to `~/.cargo/bin/cargo ...`, nothing else.
`UT` stays `ready` until U1 is done. `docs-pass.md` holds the `src/vec3.rs:21` item.

Cross-plan conflict for the release: plan-c's detailed C1 also adds a sample count to `render` but
averages identical, non-jittered rays and says not to add jitter or a scattering call. The merged
code must keep this plan's jittered loop and have C1 only pass samples through.

## Learned rules

- Autonomous mode is on for the routine loop of this run; record each in-scope decision in
  `autonomous-decisions.md` and ask only for product decisions, acceptance and plan closure.
- This run includes the user-test phase: the suite is written by one `user-story-writer`, the user
  runs `/user-test`, and approved non-interactive problems become remediation phases. Never start a
  shadow session.
- The geometry plan is not running beside this plan; its detailed B1 in
  `AGENT-INSTRUCTIONS/PLANS/plan-b/phases/` is the settled source for the shared hit-record shape.
- The output plan's C1 was detailed against the pre-materials tree and duplicates this plan's
  sampling; it must not overwrite the jittered `render` at the release.
