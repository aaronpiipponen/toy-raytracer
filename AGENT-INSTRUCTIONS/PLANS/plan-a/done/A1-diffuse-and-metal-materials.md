## Phase A1 - Diffuse and metal materials (done)

**Status:** done.
**Depends on:** none (starting tree at `e180476`).
**Gate level:** standard.

**Contract this phase fixes:**

- `src/material.rs` holds the `Material` trait. `scatter` receives the incoming ray, the hit and the
  seeded generator, and returns the attenuation colour and the scattered ray, or nothing when the
  ray is absorbed. The scattered ray starts at the hit point.
- `Lambertian` scatters along `normal + random_unit_vector(rng)` and attenuates by its albedo.
- `Metal` reflects about the normal, adds `random_unit_vector(rng) * fuzz` and attenuates by its
  albedo. A reflection whose direction points into the surface returns nothing. The fuzz factor is
  not clamped.
- `HitRecord` carries `pub material: Rc<dyn Material>` and derives nothing, so it is no longer
  `Copy`. `HittableList::hit` reads the nearest distance through `nearest.as_ref().map_or(...)`.
- `Sphere` holds `pub material: Rc<dyn Material>`, its `new` takes the material, and `hit` clones
  it into the record.
- `ray_colour(ray, world, rng)` follows scattered rays for at most `MAX_BOUNCES = 50`, multiplying
  the running colour by each attenuation. Absorption and the bounce limit return black. A miss
  multiplies the running colour by `sky_colour(ray)`.
- `to_byte` applies gamma 2 by square root after clamping.
- `render` creates one `Rng::new(SEED)` with `SEED = 7` before the pixel loops and passes it down.
  All randomness comes from it.
- The scene gives the centre sphere and the ground a `Lambertian`, and adds a `Metal` sphere of
  radius 0.25 at `(0.85, -0.25, -1.3)` with fuzz 0.3, in that order.
- `Cargo.toml` keeps no dependency, rendering stays single-threaded with no `unsafe`, and the same
  options give the same bytes.

**Guarantees later phases rely on:**

- Every object in the scene has a material and the render loop knows only `Material`, so a later
  material is added by implementing the trait and not by a branch in `main.rs`.
- The one seeded `Rng` is threaded through the render loop and the materials, so later sampling
  uses the same generator and seed.
- The sky gradient lives only in `sky_colour`, and a miss multiplies it by the running attenuation.
- The geometry plan's face-side change replaces the record's `normal` with one that always faces
  the ray and adds `front_face`, `u`, `v` and the `HitRecord::new` constructor. The shared record
  shape, including where the material field sits and how the constructor carries it, is settled
  through the coordinator pair `plan-a-A2+plan-b-B2` before A2 is detailed.
- Tests: three new material functions and one deleted render-loop test, within the REPO-RULES §3a
  cap. The two sphere tests pass an `Rc<Lambertian>` and keep their assertions.

**Acceptance evidence:** two release renders are byte-identical, and the inspected image shows a
matte red-brown centre sphere, a matte grey ground and a small grey metal sphere on the right.
Single-sample noise is expected and belongs to A3.
