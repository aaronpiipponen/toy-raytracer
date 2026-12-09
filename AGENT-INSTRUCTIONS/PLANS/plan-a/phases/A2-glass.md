## Phase A2 - Glass

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`) for the `Material` trait,
`HitRecord` with `material: Rc<dyn Material>`, and `Sphere::new(center, radius, material)`. A3 added
sampling to `render` and does not change any seam this phase touches. The shared shape with the
geometry plan is settled in `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`: A2 works against the
outward normal the record carries on this branch.
**Scope:** Add the `Dielectric` glass material to `src/material.rs` with Snell refraction, total
internal reflection and a Schlick reflection choice, and add one glass sphere to `scene()` in
`src/main.rs`. No change to `HitRecord`, `Sphere`, `Ray`, `Vec3`, the camera, the render loop,
sampling, the command line or the output.
**Gate level:** standard - bounded runtime material behavior in one module plus one scene entry, with
no stored state, external boundary or security seam.
**Simplicity statement:** Glass reads only `hit.normal`, `hit.point`, the material dispatch and
`ray_in.direction`, and keeps only the refractive index as its state. It adds no face flag, no
medium stack, no epsilon guard, no angle clamp and no second scattering path. A zero-length incoming
direction is not handled because the renderer never produces one.

**Current state (verified):**
- `src/material.rs:9` - `pub trait Material { fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>; }`.
- `src/material.rs:58` - private `fn reflect(v: Vec3, n: Vec3) -> Vec3 { v - n * (2.0 * v.dot(n)) }`.
- `src/material.rs:46` - `impl Material for Metal` already reads `hit.normal` and `ray_in.direction`.
- `src/hittable.rs:11` - `HitRecord` holds `t`, `point`, `normal` and `material: Rc<dyn Material>`, and is not `Copy`.
- `src/sphere.rs:48` - a sphere hit records the outward normal `(point - self.center) / self.radius`.
- `src/main.rs:16` - `use material::{Lambertian, Metal};`.
- `src/main.rs:54` - `fn scene() -> HittableList` adds the centre sphere, the ground and the metal
  sphere at `(0.85, -0.25, -1.3)` radius `0.25`.
- `src/main.rs:78` - `render` owns one `Rng::new(SEED)` with `SEED = 7` and passes it through
  `ray_colour` to `Material::scatter`.
- `src/rng.rs:20` - `pub fn next_f64(&mut self) -> f64` returns a value in `0..1`.
- `src/vec3.rs` - provides `dot`, `unit`, `length`, `Neg`, `Add`, `Sub`, scalar and element-wise
  multiplication; there is no refraction or Schlick helper.
- `docs/requirements.md:15` - requirement 4 already states glass refraction, total internal
  reflection, the Schlick choice and no attenuation.

**Read first (do not invent):**
- `src/material.rs` - the `Material` trait, `reflect`, and the test module's `HitRecord` construction.
- `src/hittable.rs` - the exact `HitRecord` fields and shared material type.
- `src/sphere.rs` - the record's `normal` is the sphere's outward normal.
- `src/main.rs` - imports, `scene()` order and the `Rng` handoff into `scatter`.
- `src/rng.rs` and `src/vec3.rs` - the random draw and the available vector operations.
- `docs/requirements.md` - requirements 4 and 6.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md` - what the release merge changes and what A2
  must not add on this branch.

**Build plan:**
1. `src/material.rs`, after the `Metal` impl and before `reflect`, add:
   ```rust
   /// A glass material that refracts by its refractive index.
   pub struct Dielectric {
       pub refractive_index: f64,
   }

   impl Dielectric {
       /// Create a glass material with the given refractive index, above 1.
       pub fn new(refractive_index: f64) -> Self {
           Dielectric { refractive_index }
       }
   }
   ```
2. `src/material.rs`, add `impl Material for Dielectric`:
   ```rust
   fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
       let entering = ray_in.direction.dot(hit.normal) < 0.0;
       let normal = if entering { hit.normal } else { -hit.normal };
       let eta_ratio = if entering {
           1.0 / self.refractive_index
       } else {
           self.refractive_index
       };
       let unit_direction = ray_in.direction.unit();
       let cos_theta = (-unit_direction).dot(normal).min(1.0);
       let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
       let cannot_refract = eta_ratio * sin_theta > 1.0;
       let reflectance = schlick(cos_theta, eta_ratio);
       let direction = if cannot_refract || reflectance > rng.next_f64() {
           reflect(unit_direction, normal)
       } else {
           refract(unit_direction, normal, eta_ratio)
       };
       Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
   }
   ```
   `entering` is true when the ray points into the surface, which is a negative dot product with
   the outward normal. `normal` is opposite the ray in both cases, so the refraction frame is the
   glass's frame. `eta_ratio` is the ratio of the ray's medium to the far medium. The reflection
   draw uses the one `Rng` already passed in and short-circuits under total internal reflection.
3. `src/material.rs`, next to `reflect`, add:
   ```rust
   fn refract(uv: Vec3, n: Vec3, eta_ratio: f64) -> Vec3 {
       let cos_theta = (-uv).dot(n).min(1.0);
       let r_out_perp = (uv + n * cos_theta) * eta_ratio;
       let r_out_parallel = n * -(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt();
       r_out_perp + r_out_parallel
   }

   fn schlick(cosine: f64, eta_ratio: f64) -> f64 {
       let r0 = (1.0 - eta_ratio) / (1.0 + eta_ratio);
       let r0 = r0 * r0;
       r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
   }
   ```
4. `src/main.rs:16`, change the import to
   `use material::{Dielectric, Lambertian, Metal};`.
5. `src/main.rs`, `scene()`, after the metal sphere and before `world` is returned, add:
   ```rust
   world.add(Box::new(Sphere::new(
       Vec3::new(-1.1, 0.0, -1.0),
       0.5,
       Rc::new(Dielectric::new(1.5)),
   )));
   ```
   The sphere sits left of the centre sphere, with a centre distance of 1.1 against a combined
   radius of 1.0, and its bottom meets the ground line at `y = -0.5`.
6. `src/material.rs`, tests module: add the three tests named under `Tests`. Build each `HitRecord`
   with `material: Rc::new(Dielectric::new(1.5))`.
7. No `docs/` page changes. `docs/requirements.md` requirement 4 already states the behavior this
   phase implements, and no page describes the scene inventory.

**Callers / wiring to update:**
- `src/main.rs:16` - add `Dielectric` to the `material` import.
- `src/main.rs:54` - `scene()` gains the one glass sphere.
- `src/main.rs:37` - `ray_colour` needs no change: it already calls `hit.material.scatter`.
- No other caller changes. `HitRecord`, `HittableList`, `Sphere`, `Camera`, `render`, sampling,
  seeding and output keep their current shape.

**Config / schema / migrations:**
- None. No configuration key, stored record, receipt, migration or generated file is added.

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - changed: `Dielectric` type, its `Material` implementation, the `refract` and `schlick` helpers, and three tests.
- `src/main.rs` - changed: import `Dielectric` and add one glass sphere to `scene()`.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- MUST NOT add `front_face`, `u`, `v` or any other field to `HitRecord`, and MUST NOT change
  `Sphere`, on this branch. Glass derives entering from
  `ray_in.direction.dot(hit.normal) < 0.0` against the outward normal the record carries.
- MUST NOT apply the release-merge changes from
  `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md` here.
- MUST NOT change the render loop, sampling, `Rng`, the command line, the output format or any scene
  object other than adding the one glass sphere.
- MUST NOT attenuate the ray: glass returns white attenuation.
- MUST NOT add a second reflection path, an epsilon guard, a medium stack, an angle clamp or
  per-hit material state beyond `refractive_index`.
- MUST NOT introduce another random source or draw from anything except the passed `rng`.
- MUST NOT add a dependency to `Cargo.toml`, use `unsafe`, or introduce multi-threading.

**Tests:**
- New: `src/material.rs` - `glass_refracts_an_entering_ray_toward_the_normal`: outward normal
  `(0, 0, 1)`, `point` `(0, 0, -1)`, `ray_in` origin `(0, 0, 0)` and direction `(0.5, 0, -1)`,
  `Rng::new(7)`. Assert the attenuation is `(1.0, 1.0, 1.0)` and the scattered direction is
  `(0.2981423969999719, 0.0, -0.9545214042184236)` within `1e-9`: the ray bends toward the normal.
- New: `src/material.rs` - `glass_reflects_a_leaving_ray_past_the_critical_angle`: outward normal
  `(0, 0, 1)`, `point` `(0, 0, -1)`, `ray_in` origin `(0, 0, 0)` and direction `(1, 0, 1)`, which
  points out of the glass at 45 degrees against a critical angle of about 41.8 degrees for an index
  of 1.5. Assert white attenuation and a scattered direction of
  `(0.7071067811865475, 0.0, -0.7071067811865475)` within `1e-9`.
- New: `src/material.rs` - `glass_reflects_a_grazing_entering_ray_by_schlick`: outward normal
  `(0, 0, 1)`, `point` `(0, 0, -1)`, `ray_in` origin `(0, 0, 0)` and direction `(1.0, 0, -0.001)`,
  `Rng::new(7)`. Schlick's reflectance is about `0.995` at this angle, above the generator's first
  value `0.8202`, so the ray reflects. Assert white attenuation and `scattered.direction.z > 0.0`,
  the side a reflection leaves on.
- New test functions: 3. Deleted or adapted test functions: none (maximum 3 new functions, not a
  quota, REPO-RULES §3a).
- Fast gate: `cargo test`, `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`,
  `git diff --check`.
- Conditional gates: rendered image, because a material and the scene change.
- Slow gate: none.

**Acceptance test:**
- **Executor:** agent.
- Render the scene and inspect the image:
  1. Run `cargo run --release > /tmp/opencode/a2-render.ppm`.
  2. Run the same command into `/tmp/opencode/a2-render-2.ppm` and verify the two files are
     byte-identical with `cmp`.
  3. Convert with `python3 /tmp/opencode/ppm2png.py /tmp/opencode/a2-render.ppm
     /tmp/opencode/a2-render.png` when that helper is present, otherwise open the PPM with an
     available image viewer, then read the image.
  4. Expected: a glass sphere appears left of centre with a visible rim, its interior shows the
     refracted and inverted backdrop and ground, the centre matte sphere and the right metal sphere
     look as before, and the frame has no blank or malformed region.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Dielectric` refracts, reflects under total internal reflection, chooses reflection by Schlick
      and returns white attenuation, all through `Material::scatter`.
- [ ] `src/hittable.rs` and `src/sphere.rs` are unchanged, and no `front_face`, `u` or `v` field
      exists.
- [ ] The scene contains exactly one glass sphere with refractive index 1.5 at `(-1.1, 0.0, -1.0)`
      and radius 0.5.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports functions added/deleted. Any line
      counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate pass; no slow gate applies.
- [ ] No `docs/` page needs a change: requirement 4 already describes the behavior, and the render
      still writes PPM.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists; the acceptance test has passing evidence.
- [ ] On passing evidence: compress this file into `phases/done/A2-glass.md` (frozen contract only)
      and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote the next phase and detail it,
      unless the next row is the user-test phase, then leave that row `ready` and report it.

**Exit:** A rendered image shows one glass sphere that refracts the scene behind it, and the gates
pass.
