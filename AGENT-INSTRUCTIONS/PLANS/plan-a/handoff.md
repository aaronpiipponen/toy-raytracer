# Orchestrator handoff

## Next action

Make the `phase_subagent` call for held phase A2, then follow the coordinator hold (start nothing
else; wait for `RESOLVED` from plan-b, which leads the A2/B2 resolution).

## Current state

A1 is done at `146f97a` and frozen to `done/A1-diffuse-and-metal-materials.md`; the A1 row is
`done`. A2 is `active` with no phase file: the `HitRecord` face-side/material shape must be settled
through the coordinator with plan-b's landed B1 contract before A2 is detailed. The A2/B2 hold is
armed, plan-b leads. `docs-pass.md` holds one release-pass item.

## Learned rules
