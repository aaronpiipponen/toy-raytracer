## Phase A1 - Diffuse and metal materials (done)

**Status:** done.
**Depends on:** none (starting tree at `e180476`).
**Gate level:** standard.

**Contract at completion (frozen):**

- `src/material.rs` owns the `Material` trait and the two materials. The trait's scatter contract is
  the material seam every later material and the render loop rely on: an incoming ray and a
  `HitRecord` plus the one shared `Rng` yield the attenuation colour and the scattered ray, or
  nothing when the ray is absorbed. It returns an `Option<(Colour, Ray)>`; the scattered ray starts
  at the hit point.
- `Lambertian` scatters around the surface normal by adding a random unit vector to the normal, with
  no normalisation and no near-zero guard, and attenuates by its albedo.
- `Metal` reflects the unit incoming direction about the normal, adds a random unit vector scaled by
  its fuzz factor, and returns `None` when the scattered direction points into the surface. Fuzz is
  documented as `0..=1` and is never clamped or validated.
- `HitRecord` carries the hit object's material as `Rc<dyn Material>` and keeps the outward normal.
  It no longer derives `Copy`; `HittableList::hit` reads the nearest distance through a borrow
  (`nearest.as_ref().map_or(...)`) instead of moving the record.
- `Sphere` holds an `Rc<dyn Material>` and its constructor takes the material; every hit record gets
  `Rc::clone` of it. Every object in the scene therefore has a material.
- The render loop, `ray_colour`, follows `Material::scatter` for up to 50 bounces, multiplying the
  running colour by each attenuation; an absorbed ray returns black and a ray still bouncing at the
  limit returns black. A miss returns the running colour times the one existing sky gradient
  (`sky_colour`, the single copy of that expression).
- `render` owns exactly one generator, `Rng::new(SEED)` with `SEED = 7`, before the pixel loops and
  passes `&mut rng` down; no other random source exists. Gamma 2 is applied on output in `to_byte`
  by the square root of the clamped channel; the PPM writer is otherwise unchanged.
- The scene has three objects with materials, in this order: the centre sphere with a diffuse
  `(0.7, 0.3, 0.3)` albedo, the ground with a diffuse `(0.8, 0.8, 0.8)` albedo, and a metal sphere of
  radius 0.25 at `(0.85, -0.25, -1.3)` with albedo `(0.8, 0.8, 0.8)` and fuzz 0.3. Scene values are
  literals; nothing is configured, validated or clamped.
- Tests: `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`,
  `a_metal_with_no_fuzz_reflects_about_the_normal` and
  `a_metal_reflection_into_the_surface_is_absorbed` cover the material rules; the two sphere tests
  pass a material; the obsolete normal-colouring centre-pixel test was deleted; the sky test and the
  `Rng` test are unchanged. Three test functions added, one deleted (REPO-RULES §3a cap).

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - created: the `Material` trait, `Lambertian`, `Metal`, `reflect` and `random_unit_vector`, with a tests module.
- `src/hittable.rs` - changed: `HitRecord` carries `Rc<dyn Material>`; the copy-free `map_or` borrow in `HittableList::hit`.
- `src/sphere.rs` - changed: `Sphere` holds and returns a material; tests pass one.
- `src/main.rs` - changed: `mod material`, bounce loop, `sky_colour`, seeded `Rng`, gamma in `to_byte`, scene materials and the metal sphere; one test deleted.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: repository map names `material.rs`.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**MUST NOT (still binding on later phases):**
- No dependency in `Cargo.toml`; standard library only (`std::rc::Rc`).
- All randomness goes through the one `Rng` created in `render`; keep the fixed seed, never call an OS
  or time source, never re-seed per pixel, never add a second generator.
- Single-threaded, no `unsafe`.
- No second scatter path or per-material special case in `main.rs`; the loop knows only `Material`.
- Do not clamp, validate or debug-print albedo, fuzz or the bounce count; no near-zero-direction
  guard.
- Do not re-derive the sky colour in more than one place.
- Permanent code comments and docs never mention a plan or phase.

**Exit:** every object has a material, rays scatter by it for up to 50 bounces with gamma 2 output,
the same seed renders identical bytes, and the rendered image shows a matte centre sphere, a matte
ground and a metal sphere on the right.
