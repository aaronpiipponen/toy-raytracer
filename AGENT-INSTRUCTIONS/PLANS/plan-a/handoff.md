# Orchestrator handoff

## Next action

Give the A3 receipt to a fresh `phase-advancer` in `REVIEW AND ADVANCE` mode. When it returns, run
the closing survey Z1 myself: one read-only `ops-scout` per area in parallel, then one cross-check
scout, then write the dated note in `findings/` and report it to the user.

## Current state

A1 done at `10dca72`, A2 done at `ec4c5d1`, A3 implemented and verified at `d4648c7` on branch
`plan-a` (receipt in the advancer handoff). A3 gives `render` a sample count, averages 16 jittered
rays per pixel from the single seeded `Rng`, and keeps gamma in `to_byte`; 2 tests added, 1 adapted.
Remaining: Z1 closing survey with the user's acceptance of the survey and the image, then UT.
`docs-pass.md` holds one item for the release.

Cross-plan conflict for the release, reported to the user: plan-c's detailed C1 also adds a sample
count to `render` but averages identical, non-jittered rays and says not to add jitter or a
scattering call. The merged code must keep this plan's jittered loop and have C1 only pass samples
through; plan-c's text needs adjusting before its release.

## Learned rules

- Autonomous mode is on for the routine loop of this run; record each in-scope decision in
  `autonomous-decisions.md` and ask only for product decisions, acceptance and plan closure.
- This run includes the user-test phase: when it is reached, start one `user-story-writer`, then
  wait for the user to run `/user-test`. Never start a shadow session.
- The geometry plan is not running beside this plan; its detailed B1 in
  `AGENT-INSTRUCTIONS/PLANS/plan-b/phases/` is the settled source for the shared hit-record shape.
- The output plan's C1 was detailed against the pre-materials tree and duplicates this plan's
  sampling; it must not overwrite the jittered `render` at the release.
