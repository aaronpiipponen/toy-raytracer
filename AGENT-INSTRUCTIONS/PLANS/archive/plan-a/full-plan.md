# Materials Plan

> **Status:** complete and archived (2026-12-09).
> **Scope:** materials and how rays scatter: diffuse, metal and glass, the bounce limit, samples per
> pixel and gamma correction (`docs/requirements.md` items 1 to 6).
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
| A2 | Glass | done | standard | A1 | phases/done/A2-glass.md | a glass sphere refracts | gates green, rendered image shows a glass sphere |
| A3 | Samples per pixel | done | standard | A1, A2 | phases/done/A3-samples-per-pixel.md | each pixel averages jittered samples | gates green, edges are smooth in the rendered image |
| SV | Closing survey | done | - | - | - | the survey note is accepted, or its remediation is done | the user accepts the survey results and its remediation is done |
| REL | Release | done | - | - | - | the release is complete and the plan is archived | the user runs `/release` and it completes |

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
- Glass tells entering from leaving from the outward normal already on the hit record and the ray's
  direction; it adds no face flag of its own. A2 is detailed against that record as it stands today;
  the release reconciles it with the geometry plan's ray-facing normal and `front_face`: it uses
  `front_face` as the entering test and takes the record's already ray-facing normal directly,
  dropping the local leaving flip.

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
approximation. It tells entering from leaving from the outward normal on the hit record and the
ray's direction, and works with the normal in the glass's frame. The scene gains a glass sphere.
The shared face-side shape with the geometry plan is reconciled at the release; A2 uses today's
outward normal.

### A3 - Samples per pixel

`render` takes a sample count; each pixel averages that many rays jittered inside the pixel, sharing
one seeded generator. The default is 16. This is the seam the output plan's command line uses for
`--samples`.

## Cleanup

The plan ends with the cleanup stage: `SV` surveys the materials seam, the hit record and shapes, the render loop and sampling, and the tests and docs this plan changed; `REL` releases and archives the plan. The survey includes the final rendered image and the user's acceptance of it. These rows are never detailed; the `cleanup` skill holds the instructions.

## Carry-overs

- A2 reads the outward normal the hit record carries today. The geometry plan's face-side change
  replaces that normal with one that always faces the ray and adds `front_face`; an outside hit keeps
  the same result, so the release changes A2's entering test to `front_face` and uses the record's
  already ray-facing normal directly, dropping the local leaving flip.
- The geometry plan's draft `HitRecord::new` predates A1: it has no `material` field and its sphere
  tests call a two-argument `Sphere::new`. The release extends the constructor to carry the material,
  keeps the material argument on `Sphere::new`, and updates the material-test record literals and the
  sphere tests. plan-b records no carry-over for this seam and its B1 current state assumes the old
  normal-colouring `main.rs`, so the release owns the merge.
- No HEAD test covers leaving refraction: reflection is sign-invariant, so a merge that kept the local
  leaving flip would still pass the glass tests. The release verifies the merged `Dielectric` directly;
  a new test would need the user's approval because A2 used its phase test budget.
