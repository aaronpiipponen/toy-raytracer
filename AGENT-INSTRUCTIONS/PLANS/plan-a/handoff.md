# Orchestrator handoff

## Next action

Start A3's implementer with `phase_subagent` (phase id `A3`). The A3 phase document
`phases/A3-samples-per-pixel.md` passed the orchestrator acceptance check; I removed a stray
checklist item telling the implementer to promote Z1 and softened the user-test wording on speckle.

## Current state

A1 and A2 are done (`done/A1-diffuse-and-metal-materials.md`, `done/A2-glass.md`). A3 (samples per
pixel) is active at `phases/A3-samples-per-pixel.md`: `render(width, height, samples)` averages
jittered samples from the single `Rng::new(SEED)`, `const SAMPLES = 16`, `main` passes it, two new
tests (deterministic reproducibility; noise drops with more samples) plus an adapted sky test. No
doc edit needed.

Phase order: A1 -> A2 -> A3 (active) -> Z1 (closing survey + user acceptance). `docs-pass.md` holds
one release item (`src/vec3.rs:21` plan comment). The cross-plan shape settlement is in
`full-plan.md`: the release adapts `Dielectric` to `front_face` later.

## Learned rules
