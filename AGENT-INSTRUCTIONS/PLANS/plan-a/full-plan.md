# Materials Plan

> **Status:** scoped forward plan on branch `plan-a`.
> **Scope:** materials and how rays scatter: diffuse, metal and glass, the bounce limit, samples per
> pixel and gamma correction (`docs/requirements.md` items 1 to 6).
> **Out of scope:** new shapes, face sides and texture coordinates, bounding boxes (the geometry
> plan); the PNG writer, the command line and progress output (the output plan).
> **Target:** a correct, small hobby raytracer.
>
> **How to use this plan:** expand exactly one phase into an implementation-grade phase from
> current code before coding. The user-test phase is never detailed.

## Phase status

| Phase | Title | Status | Gate level | Depends on | Phase file | Exit state | Move-on gate |
|---|---|---|---|---|---|---|---|
| A1 | Diffuse and metal materials | done | standard | - | phases/done/A1-diffuse-and-metal-materials.md | every object has a material and rays bounce by it | gates green, rendered image shows matte and metal spheres |
| A2 | Glass | done | standard | A1 | phases/done/A2-glass.md | a glass sphere refracts | gates green, rendered image shows a glass sphere |
| A3 | Samples per pixel | done | standard | A1 | phases/done/A3-samples-per-pixel.md | each pixel averages jittered samples | gates green, edges are smooth in the rendered image |
| Z1 | Closing survey and user acceptance | done | minimal | A1 + A2 + A3 | phases/done/Z1-closing-survey-and-user-acceptance.md | the plan's changes surveyed; the user accepts the image | the user accepts the survey findings and the rendered image |
| UT | User test | ready | - | - | - | the user ran /user-test and each approved non-interactive problem has a remediation phase | the user approves the merged report and its remediation is done |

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
- The hit record's shape is shared with the geometry plan and settled in
  `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`: `normal` always faces the ray, `front_face`
  records the face side, and `HitRecord::new` is the only constructor. A2 carries this branch's half
  (`front_face` and the ray-facing normal; no `u`, `v`, no constructor) so glass works unchanged
  after the release merge. Glass tells entering from leaving from `front_face`, and adds no face flag
  of its own.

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
approximation. This branch first carries its half of the shared face-side shape settled in
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`: `HitRecord` gains `front_face`, `Sphere::hit`
makes `normal` face the ray and records the face side from its outward normal, and `Sphere` keeps
its material. Glass reads `front_face` and the ray-facing normal; it adds no field of its own.
Texture coordinates and `HitRecord::new` stay with the geometry plan. The scene gains a glass
sphere.

### A3 - Samples per pixel

`render` takes a sample count; each pixel averages that many rays jittered inside the pixel, sharing
one seeded generator. The default is 16. This is the seam the output plan's command line uses for
`--samples`.

### Z1 - Closing survey and user acceptance

Done; the frozen survey contract is `phases/done/Z1-closing-survey-and-user-acceptance.md`.

### UT - User test

A couple of CLI checks of the program on this branch, run after the closing survey. The user runs
`/user-test`, and the suite is written just before the run. The seed's
`AGENT-INSTRUCTIONS/LOCAL/user-test.json` holds the exact commands and no locks. The phase has no
phase document, advancer or implementer. Each approved non-interactive problem gets a remediation
phase. No shadow session starts.

## Carry-overs

- A2 carries the `front_face` half of the shape both plans share, settled in
  `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`, so glass keeps working after the release merges
  the geometry plan's ray-facing normal.
