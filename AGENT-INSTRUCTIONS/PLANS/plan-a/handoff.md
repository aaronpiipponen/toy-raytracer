# Orchestrator handoff

## Next action

Give the U1 receipt to a fresh `phase-advancer` in `REVIEW AND ADVANCE` mode, with `UT` left for the
orchestrator. When it returns, mark `UT` done, then report the plan complete; the release closes it.

## Current state

A1 `10dca72`, A2 `ec4c5d1`, A3 `d4648c7`, Z1 accepted and done. U1 is implemented and verified:
the seed's three `cli` entries and the seven story command lines now use `~/.cargo/bin/cargo ...`,
and all three commands exit 0 under `/bin/sh`, with a 20003-line render. The product worktree stays
at `d4648c7`; the edits live in the workspace root the plugin commits. P1 is the user test's only
problem and it is remediated. `docs-pass.md` holds the `src/vec3.rs:21` item. The implementer notes
the `my-workflow` skill advises asking about `/workflow-reload`; report it, do not block on it.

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
