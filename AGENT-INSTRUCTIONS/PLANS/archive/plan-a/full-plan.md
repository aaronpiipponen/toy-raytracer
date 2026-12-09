# Materials Plan

> **Status:** complete on branch `plan-a`; closing survey accepted and user test done 2026-12-08; the
> release closes the plan.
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
| UT | User test | done | - | - | - | the user ran /user-test; its one approved problem was the tester shell's missing cargo, remediated by R1 | the report is approved and R1 is done |
| R1 | User-test CLI environment | done | minimal | UT | phases/done/R1-user-test-cli-environment.md | the configured tester commands resolve the Rust toolchain | each `cli` command runs from a bare `/bin/sh` |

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
  direction; it adds no face flag of its own. No other plan runs beside this one, so there is no
  coordinator settlement to wait for: a later face-side change in the geometry plan must revisit how
  glass derives entering and leaving.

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
No other plan runs beside this one, so there is no shared face-side shape to settle before detailing;
a later face-side change in the geometry plan revisits glass's entering/leaving derivation.

### A3 - Samples per pixel

`render` takes a sample count; each pixel averages that many rays jittered inside the pixel, sharing
one seeded generator. The default is 16. This is the seam the output plan's command line uses for
`--samples`.

### Z1 - Closing survey and user acceptance

Done and accepted on 2026-12-08. The survey note is `findings/closing-survey-2026-12-08.md`; the
frozen result and the accepted decisions are in
`phases/done/Z1-closing-survey-and-user-acceptance.md`.

### UT - User test

A couple of CLI checks of the program on this branch, run after the closing survey. The user runs
`/user-test`, and the suite is written just before the run. The seed's
`AGENT-INSTRUCTIONS/LOCAL/user-test.json` holds the exact commands and no locks. The phase has no
phase document, advancer or implementer. The report's approved non-interactive problems get one
remediation phase. No shadow session starts.

### R1 - User-test CLI environment

**Status:** done. Frozen contract: `phases/done/R1-user-test-cli-environment.md`.
**Depends on:** UT (its approved report problem P1).
**Scope:** the three `cli` entries in `AGENT-INSTRUCTIONS/LOCAL/user-test.json` name the toolchain
path `AGENT-INSTRUCTIONS/LOCAL/gates.md` documents, `~/.cargo/bin/cargo`, so `/user-test` runs its
stories from a shell whose `PATH` has no cargo. The `cli` array is the only seam: no wrapper script,
second command list or configuration key. No product code, test, story, report or plan row changes.
**Gate level:** minimal.

**Exit:** each configured tester command runs from a bare `/bin/sh` and reaches the project. The
orchestrator marks UT done on the user's instruction and does not re-run `/user-test`.


## Carry-overs

- A2 reads the outward normal the hit record carries today and derives entering/leaving from it and
  the ray direction. No other plan runs beside this one, so there is no shared shape to settle now. If
  the geometry plan later replaces the normal with one that always faces the ray, that plan must
  revisit glass's entering/leaving derivation and the wording of `docs/requirements.md` item 7.
