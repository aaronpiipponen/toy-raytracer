## Phase A1 - Diffuse and metal materials [DONE]

Implemented and verified. Build instructions retired. Later phases consume these frozen
contracts:

- `src/material.rs` owns the `Material` trait and its two materials. `scatter` returns the
  attenuation and a scattered ray from the hit point, or nothing for absorption. `Lambertian`
  scatters around the hit normal; `Metal` reflects about the normal blurred by its fuzz and
  absorbs a reflection into the surface. A2 adds glass behind this same trait; it must not add
  a second scatter path or change the render loop.
- `HitRecord` now carries the hit object's `Rc<dyn Material>` and is no longer `Copy`;
  `HittableList::hit` borrows the nearest record instead of copying it. `Sphere` holds the
  material and puts it on every record. `HitRecord.normal` is the outward normal; A2 uses it with
  the ray direction to tell entering from leaving. If the geometry plan later makes the normal face
  the ray and adds `front_face`, adapting glass is that plan's work, outside this plan.
- The render loop follows scattered rays to a 50-bounce limit, multiplying attenuation, and
  returns black on absorption or the limit; a miss returns the running colour times the single
  sky gradient. Gamma 2 is applied on output; the PPM writer is unchanged.
- One seeded `Rng` created in `render` feeds every scatter, so renders are reproducible. A3
  adds per-pixel sample averaging around this same generator only.
- The scene has three spheres: a diffuse centre sphere, a diffuse ground and a smaller metal
  sphere resting on the ground to the right; values stay literals in `scene()`.
- The repository map names `src/material.rs`. No dependency was added; no `unsafe`.
