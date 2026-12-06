# Orchestrator handoff

## Next action

Start A2's implementer with `phase_subagent` (phase id `A2`). The A2 phase document
`phases/A2-glass.md` passed the orchestrator acceptance check; one stray checklist item telling the
implementer to promote A3 was removed.

## Current state

A1 done (`done/A1-diffuse-and-metal-materials.md`, head `94bb285`). A2 (glass) is detailed and
active at `phases/A2-glass.md`: `Dielectric` in `src/material.rs` (Snell, total internal
reflection, Schlick, white attenuation) using today's outward normal, plus a glass sphere at
(-0.9, -0.2, -1.0) radius 0.3 index 1.5; two new tests; no doc edit needed. The cross-plan shape is
settled in `full-plan.md` (release adapts `Dielectric` to `front_face` later).

Phase order: A1 (done) -> A2 (active) -> A3 (samples per pixel) -> Z1 (closing survey + user
acceptance). `docs-pass.md` holds one release item (`src/vec3.rs:21` plan comment).

## Learned rules
