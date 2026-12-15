## Phase A2 - Glass

**Status:** active.
**Depends on:** A2r (done at `7c92a7a`; `phases/done/A2r-align-the-hit-record-with-the-shared-shape.md`
freezes the record shape), A1 (done at `674e544`; material trait contract). Shared design:
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` (glass part).
**Scope:** `src/material.rs` gains `Dielectric` (a refractive index) implementing `Material` with
Snell's law, total internal reflection, and Schlick's approximation, reading entering/leaving from
`hit.front_face` and using the ray-facing `hit.normal` as the frame normal. `src/main.rs` scene
gains one glass sphere. `front_face` loses its `#[allow(dead_code)]` in `src/hittable.rs` because
`Dielectric` reads it. No other material, the render loop, or geometry changes.
**Gate level:** standard - one new material on an established trait seam, with targeted tests and
the rendered image as proof. No credential, data or trust boundary is touched.
**Simplicity statement:** one struct, one `scatter` implementation and two small private helpers
(`reflect` already exists and is reused; `refract` and `schlick` are added beside it). It does not
handle dispersion, tinted glass, or a hollow sphere: a single surface call decides reflect or
refract from the hit record it is given. Attenuation is always white (no absorption), per
requirements item 4.

**Current state (verified):**
- `src/material.rs:9-11` - `Material::scatter(&self, ray_in, hit, rng) -> Option<(Colour, Ray)>`.
- `src/material.rs:13-55` - `Lambertian` and `Metal`, each a struct with a `new` constructor
  storing public fields. `Dielectric` follows this shape.
- `src/material.rs:57-59` - private `reflect(v, n)` already exists and is reused unchanged.
- `src/material.rs:61-73` - `random_unit_vector(rng)` exists for diffuse/metal randomness.
  `Dielectric` needs no random direction, only `rng.next_f64()` (`src/rng.rs:20-22`, a float in
  0..1) for the Schlick choice.
- `src/hittable.rs:12-23` - `HitRecord` carries `front_face: bool` and a ray-facing `normal`
  (frozen by A2r). `front_face` still carries `#[allow(dead_code)]` at line 16.
- `src/vec3.rs:17-37` - `dot`, `length`, `unit` exist. No cross product is needed here.
- `src/main.rs:16` - imports `Lambertian, Metal` from `material`. `src/main.rs:52-70` - `scene()`
  builds centre diffuse, ground diffuse and a metal sphere at `Vec3::new(0.85, -0.25, -1.3)`,
  radius 0.25, fuzz 0.3.
- `src/main.rs:29-45` - the render loop multiplies attenuation and follows the scattered ray for
  up to 50 bounces. A glass ray that keeps refracting consumes bounces through the loop as it
  stands, with no edit.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` - glass reads `hit.front_face` for the
  refraction ratio (`1/ior` entering, `ior` leaving) and `hit.normal` as the frame normal.
- `src/material.rs` - the trait, both existing materials, `reflect`, and the test fixtures.
- `src/hittable.rs` - the frozen record and constructor.
- `src/main.rs` - the scene and the render loop dispatch.
- `src/rng.rs` - `next_f64` range (0..1).
- `docs/requirements.md` item 4 - glass refracts by its refractive index using Snell's law,
  reflects on total internal reflection, chooses reflection by Schlick's approximation otherwise,
  and does not attenuate. No doc page changes: item 4 already states this behaviour, and
  `README.md` makes no claim this phase falsifies.

**Build plan:**

1. `src/material.rs`, after `Metal` (after line 55) and before `reflect` - add `Dielectric` and
   its `Material` implementation:

   ```rust
   /// A glass surface material.
   ///
   /// The refractive index is greater than 1.
   pub struct Dielectric {
       pub ior: f64,
   }

   impl Dielectric {
       pub fn new(ior: f64) -> Self {
           Dielectric { ior }
       }
   }

   impl Material for Dielectric {
       fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
           let attenuation = Vec3::new(1.0, 1.0, 1.0);
           let refraction_ratio = if hit.front_face {
               1.0 / self.ior
           } else {
               self.ior
           };
           let unit_direction = ray_in.direction.unit();
           let cos_theta = (-unit_direction).dot(hit.normal).min(1.0);
           let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
           let cannot_refract = refraction_ratio * sin_theta > 1.0;
           let direction = if cannot_refract
               || schlick(cos_theta, refraction_ratio) > rng.next_f64()
           {
               reflect(unit_direction, hit.normal)
           } else {
               refract(unit_direction, hit.normal, refraction_ratio)
           };
           Some((attenuation, Ray::new(hit.point, direction)))
       }
   }
   ```

   The `||` short-circuits: on total internal reflection Schlick and the generator are not
   consulted. `scatter` always returns `Some`: glass never absorbs.
2. `src/material.rs`, beside `reflect` (after line 59) - add the two private helpers:

   ```rust
   fn refract(unit_direction: Vec3, normal: Vec3, refraction_ratio: f64) -> Vec3 {
       let cos_theta = (-unit_direction).dot(normal);
       let r_out_perp = (unit_direction + normal * cos_theta) * refraction_ratio;
       let r_out_parallel = normal * (-(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt());
       r_out_perp + r_out_parallel
   }

   fn schlick(cosine: f64, refraction_ratio: f64) -> f64 {
       let r0 = (1.0 - refraction_ratio) / (1.0 + refraction_ratio);
       r0 * r0 + (1.0 - r0 * r0) * (1.0 - cosine).powi(5)
   }
   ```

   `refract` is only called when `cannot_refract` is false, so the quantity under the root is
   non-negative apart from rounding, which `.abs()` absorbs. No validation is added.
3. `src/hittable.rs:16` - delete the `#[allow(dead_code)]` line above `front_face`. Keep the
   attributes on `u` and `v` (lines 18 and 20): nothing reads them yet.
4. `src/main.rs` - import `Dielectric` (line 16 becomes
   `use material::{Dielectric, Lambertian, Metal};`) and add one sphere to `scene()` before the
   closing `world` return (after the metal sphere, line 68):

   ```rust
   world.add(Box::new(Sphere::new(
       Vec3::new(-1.0, 0.0, -1.0),
       0.5,
       Rc::new(Dielectric::new(1.5)),
   )));
   ```

   The existing centre, ground and metal spheres keep their positions and materials.

**Callers / wiring to update:**
- `src/main.rs:34` - the render loop already dispatches through `hit.material.scatter`; no edit.
- `src/main.rs:16,68` - import and scene addition in build step 4.
- No other file names a material constructor. A search for `Dielectric` after the change returns
  only the definition, the scene line and the tests below.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none added. The refractive index lives on the
  `Dielectric` value the scene owns, as with `Metal::fuzz`.

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - changed: `Dielectric` material with Snell's law, total internal reflection and Schlick's approximation, plus three tests
- `src/hittable.rs` - changed: `front_face` loses its `#[allow(dead_code)]` attribute because `Dielectric` reads it
- `src/main.rs` - changed: scene gains a glass sphere at `(-1.0, 0.0, -1.0)` with radius 0.5 and refractive index 1.5; `Dielectric` imported
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not change the `Material` trait signature, `Lambertian`, `Metal`, or `reflect`.
- Do not store attenuation other than white, and do not return `None` from `Dielectric::scatter`.
- Do not read an outward normal: the frame normal is the ray-facing `hit.normal`, and
  entering/leaving comes only from `hit.front_face`.
- Do not add dispersion, a hollow-sphere pair, or any second constructor or field to `Dielectric`.
- Do not add any dependency to `Cargo.toml` and do not use `unsafe` (domain invariants 1 and 3).
- Do not add plan or phase references in code comments.
- Do not touch `docs/`, `README.md`, the samples-per-pixel work (A3, held), or another plan's files.

**Tests:**
- New (3 functions, the phase maximum; all in `src/material.rs` `mod tests`, each a coherent
  behaviour). Every fixture builds its `HitRecord` through `HitRecord::new` and passes the same
  `Ray` to `scatter` as `ray_in`. `Rng::new(7)` gives a first `next_f64` of about 0.82, above the
  Schlick value 0.04 at normal incidence and 0.0403 at cosine 0.8 in these cases, so the refract
  branch is deterministic for that seed.
  - `a_glass_ray_entering_at_an_angle_refracts_toward_the_normal`: `Dielectric::new(1.5)`. Hit
    point `Vec3::new(0.0, 0.0, -1.0)`, outward normal `Vec3::new(0.0, 0.0, 1.0)`, ray direction
    `Vec3::new(0.6, 0.0, -0.8)` (unit; cosine 0.8, sine 0.6; ratio 2/3). Expect attenuation
    `Vec3::new(1.0, 1.0, 1.0)`, scattered origin equal to the hit point, and direction components
    within `1e-9` of `Vec3::new(0.4, 0.0, -0.916515138991168)`.
  - `a_glass_ray_leaving_at_an_angle_refracts_away_from_the_normal`: same material. Outward normal
    `Vec3::new(0.0, 0.0, 1.0)` and ray direction `Vec3::new(0.6, 0.0, 0.8)`, so the constructor
    records `front_face` false and the stored normal `(0, 0, -1)`; ratio 1.5. Expect attenuation
    white, origin equal to the hit point, and direction within `1e-9` of
    `Vec3::new(0.9, 0.0, 0.4358898943540673)`.
  - `a_glass_ray_inside_at_a_shallow_angle_reflects`: same material. Outward normal
    `Vec3::new(0.0, 0.0, 1.0)` and ray direction `Vec3::new(0.9, 0.0, 0.4358898943540673)`, so
    cosine against the stored normal `(0, 0, -1)` is 0.4358898943540673 and sine is 0.9; ratio
    times sine is 1.35, above 1. Expect attenuation white, origin equal to the hit point, and
    direction within `1e-9` of `Vec3::new(0.9, 0.0, -0.4358898943540673)` (the reflection).
- Changed (adapted, no new functions): none. Existing tests are untouched.
- Deleted: none.
- Fast gate: `cargo test`, then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`,
  `git diff --check`.
- Conditional gates: rendered image, because a scene material and the scatter path change. Render
  with `cargo run --release > /tmp/opencode/render-a2.ppm` and confirm the glass sphere on the
  left shows the scene through and around it, the centre diffuse sphere, the metal sphere and the
  sky are present, and there is no black or flat region. Agent-generation gate: none.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- Run the rendered-image command above. The 200 by 100 PPM opens and shows a refracting glass
  sphere. The three material tests prove entering, leaving and total internal reflection; this
  render proves the scene dispatch through the record still works end to end.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Dielectric` carries only `ior`, implements `scatter` exactly as build step 1 states, and
  always returns white attenuation with a scattered ray.
- [ ] Entering uses ratio `1/ior` and leaving uses `ior`, both from `hit.front_face`; the frame
  normal is `hit.normal`.
- [ ] `refract` and `schlick` exist beside `reflect` with no other new helper, field or constructor.
- [ ] `front_face` no longer carries `#[allow(dead_code)]`; `u` and `v` still do.
- [ ] The scene gains exactly the one glass sphere in build step 4; other spheres unchanged.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added, 0 adapted,
  0 deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate pass; no slow gate applies.
- [ ] No `docs/` page needed a change; requirements item 4 is accurate for this behaviour.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists.
- [ ] On passing evidence: compress this file into `phases/done/A2-glass.md` (frozen contract
  only) and flip the `full-plan.md` status row to `done`.

**Exit:** a glass sphere sits in the scene and refracts, rays enter and leave by `front_face`,
total internal reflection reflects, diffuse and metal scatter unchanged, and all gates are green.
