## Phase A2 - Glass

**Status:** active.
**Depends on:** A1 (`done/A1-diffuse-and-metal-materials.md`): the `Material` trait, `HitRecord` carrying the hit object's `Rc<dyn Material>` and its outward `normal`, `Sphere::new` taking a material, and the scene plus bounce loop in `src/main.rs`.
**Scope:** add `Dielectric` (glass) to `src/material.rs`, using Snell's law, total internal reflection and Schlick's approximation, and add one glass sphere to the fixed scene in `src/main.rs`. The outward `HitRecord.normal` is used as-is to tell entering from leaving. No change to `HitRecord`, `Sphere`, the render loop, sampling, the command line, or docs.
**Gate level:** standard - bounded material math plus one scene object; no migrations, configuration, durable data or trust boundary.
**Simplicity statement:** Only the fixed-scene glass is supported: a refractive index chosen in the scene (1.5), no validation of the index, no dispersion or per-wavelength behaviour, no specular tint, no face-side flag and no new normal convention. Degenerate rays take the same formula path as any other value; there is no separate error handling. No legacy or defensive code exists to delete in this phase.

**Current state (verified):**
- `src/material.rs:9-12` - `pub trait Material { fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>; }`.
- `src/material.rs:15-57` - `Lambertian` and `Metal` each implement `Material`; `Metal::scatter` at lines 48-56 calls `reflect(ray_in.direction.unit(), hit.normal)`.
- `src/material.rs:59-62` - private `fn reflect(v: Vec3, n: Vec3) -> Vec3 { v - n * (2.0 * v.dot(n)) }`.
- `src/material.rs:64-77` - private `fn random_unit_vector(rng: &mut Rng) -> Vec3` (not needed by glass).
- `src/material.rs:79-141` - `mod tests` with helper `fn hit_with(normal: Vec3, material: Rc<dyn Material>) -> HitRecord` (t = 1.0, point = (0, 0, -1)) and three existing tests.
- `src/hittable.rs:9-16` - `HitRecord { t, point, normal, material }`; `normal` is the outward normal written by the shape.
- `src/sphere.rs:44-50` - `normal: (point - self.center) / self.radius`, always outward.
- `src/ray.rs:5-18` - `Ray { origin, direction }`, `Ray::new(origin, direction)`, `at(t)`.
- `src/vec3.rs:12-82` - `Vec3::new`, `dot`, `length`, `unit`, operators, and `pub type Colour = Vec3`.
- `src/rng.rs:7-22` - `Rng::new(seed: u64)` and `next_f64()` in 0..1; seeded with `SEED` in `src/main.rs:24`.
- `src/main.rs:14-20` - module imports, including `use material::{Lambertian, Metal};` at line 16.
- `src/main.rs:54-72` - `scene()`: red `Lambertian` sphere at (0, 0, -1) radius 0.5, grey `Lambertian` ground sphere at (0, -100.5, -1) radius 100, and a `Metal` sphere at (0.85, -0.25, -1.3) radius 0.25 with fuzz 0.3.
- `src/main.rs:29-46` - `ray_colour` calls `hit.material.scatter(&ray, &hit, rng)` and multiplies the attenuation; a scatter returning `None` is black.
- `docs/requirements.md:15-16` - requirement 4 already names exactly this glass behaviour: Snell refraction, total internal reflection, Schlick choice, no attenuation.

**Read first (do not invent):**
- `src/material.rs` - the exact `Material` signature, the private `reflect(v, n)` helper, and the `hit_with` test helper; reuse them, do not rewrite them.
- `src/hittable.rs` - `HitRecord` field names and the outward-normal contract; the phase reads `normal` only.
- `src/sphere.rs` - confirms the returned normal is outward, which is why `Dielectric` must orient it.
- `src/ray.rs` - `Ray::new` and `ray_in.direction`.
- `src/vec3.rs` - `Vec3` operators and `Colour`; `Colour::new(1.0, 1.0, 1.0)` is the glass attenuation.
- `src/rng.rs` - `next_f64()` returns a value in 0..1; it is the only randomness the Schlick branch may use.
- `src/main.rs` - the imports, `scene()`, and the fact that `ray_colour` already handles any `Material`.
- `docs/requirements.md` - requirement 4 is the contract; no doc text changes are needed.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the rendered-image conditional gate and the PPM form used until the command-line phase lands.

**Build plan:**
1. `src/material.rs`, after the `impl Material for Metal` block (line 57) and before `fn reflect`, add the struct and constructor:
   ```rust
   /// A glass material: refracts by its refractive index, reflects on total internal reflection,
   /// and otherwise reflects with Schlick's approximation of the Fresnel reflectance.
   pub struct Dielectric {
       pub refractive_index: f64,
   }

   impl Dielectric {
       /// A glass material with the given refractive index.
       pub fn new(refractive_index: f64) -> Self {
           Dielectric { refractive_index }
       }
   }
   ```
2. `src/material.rs`, same file, add `impl Material for Dielectric` with this exact behaviour (the new code uses the existing `reflect` helper):
   ```rust
   impl Material for Dielectric {
       fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
           let unit_direction = ray_in.direction.unit();
           let entering = unit_direction.dot(hit.normal) < 0.0;
           let normal = if entering { hit.normal } else { -hit.normal };
           let eta_ratio = if entering {
               1.0 / self.refractive_index
           } else {
               self.refractive_index
           };
           let cos_theta = (-unit_direction).dot(normal).min(1.0);
           let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
           let direction = if eta_ratio * sin_theta > 1.0
               || schlick(cos_theta, eta_ratio) > rng.next_f64()
           {
               reflect(unit_direction, normal)
           } else {
               refract(unit_direction, normal, eta_ratio)
           };
           Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
       }
   }
   ```
   `entering` is a ray travelling against the outward normal (`dot < 0`); the oriented `normal` faces against the ray. `eta_ratio` is the ratio `n1 / n2` (air to glass when entering, glass to air when leaving). The short-circuit `||` means total internal reflection never draws from the RNG; the Schlick branch draws exactly once. Keep that order so the seeded tests below stay deterministic.
3. `src/material.rs`, near `fn reflect`, add the two private helpers:
   ```rust
   /// The direction a unit direction refracts to across a normal that faces against it.
   fn refract(direction: Vec3, normal: Vec3, eta_ratio: f64) -> Vec3 {
       let cos_theta = (-direction).dot(normal).min(1.0);
       let r_out_perp = (direction + normal * cos_theta) * eta_ratio;
       let r_out_parallel = normal * -(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt();
       r_out_perp + r_out_parallel
   }

   /// Schlick's approximation of the reflectance, from the incident cosine and the index ratio.
   fn schlick(cosine: f64, eta_ratio: f64) -> f64 {
       let r0 = ((1.0 - eta_ratio) / (1.0 + eta_ratio)).powi(2);
       r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
   }
   ```
   The `.abs()` under the square root keeps the direction valid when rounding makes the parallel term very slightly negative; it is part of the refraction formula, not a recovery path.
4. `src/main.rs:16` - change `use material::{Lambertian, Metal};` to `use material::{Dielectric, Lambertian, Metal};`.
5. `src/main.rs`, `scene()` after the `Metal` sphere (after line 70) - add the glass sphere:
   ```rust
   world.add(Box::new(Sphere::new(
       Vec3::new(-0.9, -0.2, -1.0),
       0.3,
       Rc::new(Dielectric::new(1.5)),
   )));
   ```
   It rests on the ground (bottom at y = -0.5), clears the central sphere (centre distance ~0.92, radii sum 0.8) and leaves the metal sphere on the right.
6. `src/material.rs`, `mod tests` - add the two tests in the Tests section below, after the existing metal tests.
7. Docs - no `docs/` page changes. Re-read `docs/requirements.md` item 4 and `README.md` and confirm both stay accurate: requirement 4 already states the glass contract, and the README still describes one fixed scene. Do not edit either.

**Callers / wiring to update:**
- `src/main.rs:16` - import `Dielectric` alongside the other materials.
- `src/main.rs:66-70` (after the existing `Metal` sphere in `scene()`) - add the glass sphere shown in step 5. No other caller changes: `ray_colour` already calls `hit.material.scatter` and handles `Option`.

**Config / schema / migrations:**
- None. No config key, schema, migration or generated file.
- Retained records and their named consumer/owner: none. The phase adds no record, receipt or stored field.

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - changed: add `Dielectric`, its `Material` impl, `refract` and `schlick` helpers, and two tests.
- `src/main.rs` - changed: import `Dielectric` and add the glass sphere to `scene()`.
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add a dependency to `Cargo.toml`; everything uses the standard library.
- Do not add a face-side flag, do not change `HitRecord`, and do not make the normal ray-facing. Glass derives entering/leaving from today's outward `normal` and `ray_in.direction`; the release adapts `Dielectric` to the geometry plan's `front_face` later.
- Do not change the `Material` trait or the `Lambertian`/`Metal` behavior; glass is one more `impl Material`.
- Do not create a second RNG: every random value comes from the `rng` argument seeded in `render`; glass uses `next_f64()` only for the Schlick choice.
- Do not add tinted/attenuating glass: the attenuation is exactly `Colour::new(1.0, 1.0, 1.0)`.
- Do not add dispersion, wavelength handling, index validation, error branches or fallback directions.
- Do not use `unsafe` or threads, and do not touch sampling, the command line or the output format.
- Do not add more than the two new tests; do not rewrite the existing material tests.
- Do not write plan or phase references into code, comments or docs.

**Tests:**
- New: `src/material.rs` - `a_glass_ray_leaving_beyond_the_critical_angle_reflects`: outward normal (0, 0, 1), ray direction (0.8, 0, 0.6) (a unit vector leaving the surface), `Dielectric::new(1.5)`, `Rng::new(7)`; `scatter` returns white attenuation and the scattered direction (0.8, 0, -0.6), because 1.5 × sin θ = 1.2 > 1 forces total internal reflection.
- New: `src/material.rs` - `a_glass_ray_entering_refracts_toward_the_normal`: outward normal (0, 0, 1), ray direction (0.6, 0, -0.8) (a unit vector entering the surface), `Dielectric::new(1.5)`, `Rng::new(7)`; `scatter` returns white attenuation and direction (0.4, 0, -√0.84). At this angle Schlick reflectance is about 0.040 and the seed's first `next_f64()` is about 0.820, so the refraction branch is taken; compare components with `1e-9` tolerance as the existing metal test does.
- Reuse the existing `hit_with` helper; change or delete no existing test.
- Fast gate: `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered-image gate required because `src/material.rs` and the scene change. Run `~/.cargo/bin/cargo run --release > /tmp/opencode/a2-render.ppm` (the PPM form used until the command-line phase lands). Viewing is part of the user test below.
- Slow gate (>2 minutes): none.

**User test (acceptance):**
- **Executor:** agent.
- Render the fixed 200×100 scene: `~/.cargo/bin/cargo run --release > /tmp/opencode/a2-render.ppm`.
- Convert that PPM to a PNG in `/tmp/opencode` with a throwaway standard-library Python/zlib snippet kept out of the repository (no PPM viewer is installed), or use any available image viewer, and open the PNG with the Read tool.
- Confirm: a glass sphere sits on the ground at the left of the central red sphere and shows the background and neighbouring sphere bent through it, with a reflective rim; the red diffuse sphere, the grey metal sphere and the sky gradient are otherwise unchanged. Black speckles are expected because A3 has not added sampling yet.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Dielectric` uses today's outward `HitRecord.normal` plus the ray direction; `HitRecord`, the `Material` trait and the normal convention are unchanged.
- [ ] Total internal reflection, Snell refraction, Schlick's choice and white attenuation match `docs/requirements.md` item 4.
- [ ] The scene renders with a visible glass sphere in the rendered-image gate; `docs/requirements.md` and `README.md` were re-read and remain accurate with no edit.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a): two new test functions, no existing test rewritten; receipt reports functions added/deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate and the justified rendered-image conditional gate pass.
- [ ] No dependency, no `unsafe`, no second RNG stream, no unrelated file changed.
- [ ] Safety commit on `plan-a`.
- [ ] Revision-bound verification receipt exists; user test has passing evidence.
- [ ] On passing evidence: compress this file into `done/A2-glass.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.

**Exit:** the fixed scene renders a glass sphere that refracts by Snell's law, reflects on total internal reflection and chooses reflection by Schlick's approximation, with all gates green and the rendered image showing the glass sphere.
