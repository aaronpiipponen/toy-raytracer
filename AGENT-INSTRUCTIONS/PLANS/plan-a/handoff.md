# Orchestrator handoff

## Next action

Run `REVIEW AND ADVANCE` for A1 (implementer head `94bb285`, receipt in the advancer prompt). No
user-specific test was required. After it advances, A2 becomes the next detailed phase.

## Current state

A1 is implemented on branch `plan-a` (base `e180476`, head `94bb285`): `src/material.rs` with
`Material`, `Lambertian`, `Metal`; `HitRecord` carries `Rc<dyn Material>`; `Sphere` holds a
material; the render loop bounces up to 50 times with gamma 2 and one seeded `Rng`; the image shows
a matte centre sphere, matte ground and a metal sphere. Fast gate and rendered-image gate passed;
single-sample speckle is expected and A3 fixes it. `AGENT-INSTRUCTIONS/LOCAL/project.md` names the
new module. `docs-pass.md` holds one release item (`src/vec3.rs:21` plan comment).

Phase order: A1 -> A2 (glass) -> A3 (samples per pixel) -> Z1 (closing survey + user acceptance).
A2 shares the hit-record normal shape with the geometry plan; no coordinator watches this run, so
A2's face-side shape must be checked against current code when A2 is detailed.

## Learned rules
