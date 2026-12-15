# Materials Plan

> **Status:** scoped forward plan on branch `plan-a`.
> **Scope:** materials and how rays scatter: diffuse, metal and glass, the bounce limit, samples per
> pixel and gamma correction (`docs/requirements.md` items 1 to 6).
> Every phase runs requirement 14's `cargo build`, `cargo test`, `cargo clippy -- -D warnings` and `cargo fmt --check` as its fast gate; the closing survey records the final passing run.
> **Out of scope:** new shapes, face sides and texture coordinates, bounding boxes (the geometry
> plan); the PNG writer, the command line and progress output (the output plan).
> **Target:** a correct, small hobby raytracer.
>
> **How to use this plan:** expand exactly one phase into an implementation-grade phase from
> current code before coding. The cleanup rows are never detailed.

## Phase status

| Phase | Title | Status | Gate level | Depends on | Phase file | Exit state | Move-on gate |
|---|---|---|---|---|---|---|---|
| A1 | Diffuse and metal materials | done | standard | - | phases/done/A1-diffuse-and-metal-materials.md | every object has a material and rays bounce by it | gates green, rendered image shows matte and metal spheres |
| A2r | Align the hit record with the shared shape | done | standard | A1 | `phases/done/A2r-align-the-hit-record-with-the-shared-shape.md` | the record matches the shared shape and every build goes through the one constructor | gates green, rendered image unchanged in kind |
| A2 | Glass | done | standard | A2r | `phases/done/A2-glass.md` | a glass sphere refracts | gates green, rendered image shows a glass sphere |
| A3r | Align render with the shared design | done | full | A1, A2 | `phases/done/A3r-align-render-with-the-shared-design.md` | `render(width, height, samples)` averages jittered samples from one seeded generator in the pinned draw order, gamma stays in `to_byte` | gates green, rendered image shows smooth edges |
| A3 | Samples per pixel | done | standard | A1, A3r | `phases/done/A3-samples-per-pixel.md` | each pixel averages jittered samples | gates green, edges are smooth in the rendered image |
| SV | Closing survey | planned | - | - | - | the survey note is accepted, or its remediation is done | the user accepts the survey results and its remediation is done |
| REL | Release | ready | - | - | - | the release is complete and the plan is archived | the user runs `/release` and it completes |

## How to implement this plan

Read `docs/requirements.md` and the code a phase touches before detailing it. Never invent a name.
Commit whenever useful. Run the fast gate in `AGENT-INSTRUCTIONS/LOCAL/gates.md`.

## Binding design rules

- A material is a trait, `Material`, in a new `src/material.rs`: given the incoming ray and the
  hit, it returns the attenuation and the scattered ray, or nothing when the ray is absorbed.
  Objects share materials as `Rc<dyn Material>`.
- The hit record carries the material of the object that was hit, so the render loop can scatter
  without knowing the object.
- All randomness uses `src/rng.rs` with a fixed seed.
- Glass tells entering from leaving from `front_face` on the hit record and works in the frame of
  the ray-facing `normal`. A2r aligns the record with that shared shape before A2 is detailed.

## Starting state

`src/main.rs` colours a hit by its normal; there is no material and no bounce. `HitRecord` in
`src/hittable.rs` holds `t`, `point` and `normal`; `Sphere` in `src/sphere.rs` holds a centre and a
radius. `src/rng.rs` exists and is unused.

## Scoped phases

### A1 - Diffuse and metal materials

`src/material.rs` with the `Material` trait and two materials, diffuse (`Lambertian`, an albedo)
and metal (`Metal`, an albedo and a fuzz factor). `HitRecord` gains the hit object's material;
`Sphere` gains a material and puts it on the record. The render loop in `src/main.rs` follows
scattered rays up to 50 bounces and applies gamma 2 on output. The scene gives the centre sphere a
diffuse material, the ground a diffuse material, and adds a metal sphere.

### A2 - Glass

A `Dielectric` material with a refractive index: Snell's law, total internal reflection, Schlick's
approximation. It tells entering from leaving from `front_face` on the hit record (refraction ratio
`1/ior` entering, `ior` leaving) and uses the ray-facing `normal` as the frame normal. The scene
gains a glass sphere. A2r settles the hit record shape before this phase is detailed.

### A3 - Samples per pixel

`render` takes a sample count; each pixel averages that many rays jittered inside the pixel, sharing
one seeded generator. The default is 16. This is the seam the output plan's command line uses for
`--samples`.

## Cleanup

The plan ends with the cleanup stage: `SV` surveys the materials seam, the hit record and shapes, the render loop and sampling, and the tests and docs this plan changed; `REL` releases and archives the plan. The survey includes the final rendered image and the user's acceptance of it. These rows are never detailed; the `cleanup` skill holds the instructions.

## Carry-overs

- A2 is re-detailed after A2r returns to planned. It reads `hit.front_face` and the ray-facing
  `hit.normal` under the shared shape in `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`.
