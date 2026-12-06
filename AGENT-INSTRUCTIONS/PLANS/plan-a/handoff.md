# Orchestrator handoff

## Next action

Run a fresh `phase-advancer` in DETAIL ACTIVE mode for phase A2, with the settled face-side
decision recorded in `autonomous-decisions.md`.

## Current state

A1 is done and committed at `5d2123a`; its frozen contract is `done/A1-diffuse-and-metal-materials.md`.
A2 is active but has no phase document. This is a serial run with no parallel geometry plan, so
A2 is detailed against the current outward normal with no face flag; A3 follows. `docs-pass.md`
holds one release item. Autonomous mode is on for this run.

## Learned rules
