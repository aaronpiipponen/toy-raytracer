## Phase A2 - Glass

**Status:** active.
**Depends on:** A2r (`done/A2r-adopt-the-face-side-hit-record.md`) and A1 (`done/A1-diffuse-and-metal-materials.md`). The settled face-side shape is `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`.
**Scope:** add one material, `Dielectric`, in `src/material.rs`: Snell's law refraction, total internal reflection and Schlick's approximation, with entering and leaving chosen from `hit.front_face` and the ray-facing `hit.normal`, and no attenuation. The scene in `src/main.rs` gains one glass sphere. No new shape, no change to `HitRecord`, `Sphere`, the `Material` trait, the existing materials, the bounce loop or the output.
**Gate level:** standard - one new material changes runtime scatter behaviour that the render loop consumes, with no durable state, configuration, schema or security seam. Targeted material tests, the fast gate and the rendered-image conditional gate are enough.
**Simplicity statement:** `Dielectric` is one more `Material` implementor beside `Lambertian` and `Metal`. It reads the face side the hit record already carries, adds no second face flag, no beer-Lambert absorption, no tint and no clamping or validation of the refractive index, and no degenerate-ray guard. It reuses the existing private `reflect` helper and the existing seeded `Rng`. No duplicate scattering path or material abstraction is added.

**Current state (verified):**
- `src/material.rs:1-12` - the header and `pub trait Material { fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>; }`.
- `src/material.rs:14-31` - `Lambertian` with `pub albedo: Colour` and `pub fn new(albedo: Colour) -> Self`; its `scatter` returns `self.albedo` and `Ray::new(hit.point, hit.normal + random_unit_vector(rng))`.
- `src/material.rs:33-57` - `Metal` with `pub albedo: Colour` and `pub fuzz: f64`, `pub fn new(albedo: Colour, fuzz: f64) -> Self`, and its `scatter`, which uses `reflect(ray_in.direction.unit(), hit.normal)` and absorbs when `scattered.dot(hit.normal) <= 0.0`.
- `src/material.rs:59-75` - `fn reflect(v: Vec3, n: Vec3) -> Vec3` and `fn random_unit_vector(rng: &mut Rng) -> Vec3`. Both stay as they are; `reflect` is reused by the new material.
- `src/material.rs:77-140` - the test module: `fn record(ray: &Ray, outward_normal: Vec3, material: Rc<dyn Material>) -> HitRecord` builds through `HitRecord::new`, and three tests cover the diffuse scatter, the zero-fuzz metal reflection and a fuzzed metal absorption.
- `src/hittable.rs:12-23` - `HitRecord` holds `t`, `point`, `normal`, `front_face: bool`, `u`, `v` and `material: Rc<dyn Material>`. `normal` always faces against the incoming ray; `front_face` is true on an outside hit.
- `src/hittable.rs:25-53` - `HitRecord::new(ray, t, point, outward_normal, u, v, material)` sets `front_face = ray.direction.dot(outward_normal) < 0.0` and flips the normal on a back-face hit.
- `src/sphere.rs:27-61` - `impl Hittable for Sphere` builds every record through `HitRecord::new` with latitude/longitude `u`, `v`; unchanged by this phase.
- `src/main.rs:16` - `use material::{Lambertian, Metal};`; `src/main.rs:54-72` - `fn scene() -> HittableList` adds a diffuse centre sphere at `(0, 0, -1)` with radius `0.5`, a diffuse ground sphere at `(0, -100.5, -1)` with radius `100` and a metal sphere at `(0.85, -0.25, -1.3)` with radius `0.25` and fuzz `0.3`.
- `src/main.rs:29-46` - `ray_colour` calls `hit.material.scatter(&ray, &hit, rng)` for up to `MAX_BOUNCES = 50`; no change.
- `src/ray.rs:5-18` - `Ray { pub origin: Vec3, pub direction: Vec3 }` with `Ray::new` and `Ray::at`; `direction` is unnormalised.
- `src/rng.rs:7-22` - `Rng::new(seed: u64)` and `Rng::next_f64() -> f64` in `0..1`. The same seed gives the same sequence.
- `src/vec3.rs:12-80` - `Vec3::new`, `dot`, `length`, `unit`, and the `Add`, `Sub`, `Neg`, `Mul<f64>`, `Mul<Vec3>` and `Div<f64>` operators; `Colour` is `Vec3`.
- `docs/requirements.md` item 4 already states the glass behaviour and item 6 fixes the seeded generator, so no documentation page changes.
- `README.md` describes the program in one line and lists no scene contents, so it does not change.

**Read first (do not invent):**
- `src/material.rs` - whole file: the trait, `Lambertian`, `Metal`, `reflect`, `random_unit_vector` and the test module.
- `src/hittable.rs` - `HitRecord` fields and `HitRecord::new`, because the new material reads `hit.front_face`, `hit.normal` and `hit.point`.
- `src/sphere.rs` - how a record is built and the existing test style.
- `src/main.rs` - `scene`, the `material` import and `ray_colour`.
- `src/ray.rs`, `src/rng.rs`, `src/vec3.rs` - the exact types and operators the new material uses.
- `docs/requirements.md` items 4 and 6 - the behaviour this phase makes real.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/done/A1-diffuse-and-metal-materials.md` - the material trait and the seeded-generator contract.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/done/A2r-adopt-the-face-side-hit-record.md` - the face-side contract the material consumes.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` - the rule that `Dielectric` uses `front_face` and the ray-facing normal and adds no second face flag.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - no dependency, single-threaded, no `unsafe`; one concept per module; every module starts with a `//!` line.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image conditional gate.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for doc comments and test names.

**Build plan:**
1. `src/material.rs`, after the `impl Material for Metal` block (after line 57) and before `fn reflect`, add:
   ```rust
   /// A clear material that refracts by its refractive index and reflects by total internal
   /// reflection or Schlick's approximation.
   pub struct Dielectric {
       pub refractive_index: f64,
   }

   impl Dielectric {
       /// A glass material with the given refractive index.
       pub fn new(refractive_index: f64) -> Self {
           Dielectric { refractive_index }
       }
   }

   impl Material for Dielectric {
       fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
           let refraction_ratio = if hit.front_face {
               1.0 / self.refractive_index
           } else {
               self.refractive_index
           };
           let unit_direction = ray_in.direction.unit();
           let cos_theta = (-unit_direction).dot(hit.normal).min(1.0);
           let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
           let cannot_refract = refraction_ratio * sin_theta > 1.0;
           let direction = if cannot_refract || schlick(cos_theta, refraction_ratio) > rng.next_f64()
           {
               reflect(unit_direction, hit.normal)
           } else {
               refract(unit_direction, hit.normal, refraction_ratio)
           };
           Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
       }
   }
   ```
   The material always returns some attenuation of white, because glass does not attenuate. `front_face` true means the ray enters, so the ratio is `1.0 / refractive_index`; false means it leaves, so the ratio is `refractive_index`. It reads the ray-facing `hit.normal` for the cosine and adds no second face flag.
2. `src/material.rs`, after `fn reflect` (after line 61), add the two helpers the material uses:
   ```rust
   fn refract(unit_direction: Vec3, normal: Vec3, ratio: f64) -> Vec3 {
       let cos_theta = (-unit_direction).dot(normal).min(1.0);
       let perpendicular = (unit_direction + normal * cos_theta) * ratio;
       let parallel = -normal * (1.0 - perpendicular.dot(perpendicular)).sqrt();
       perpendicular + parallel
   }

   fn schlick(cosine: f64, refractive_index: f64) -> f64 {
       let r0 = (1.0 - refractive_index) / (1.0 + refractive_index);
       let r0 = r0 * r0;
       r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
   }
   ```
   `refract` applies Snell's law and returns a unit direction. `schlick` returns the reflection probability for the given cosine and index ratio.
3. `src/main.rs:16` - change the import to `use material::{Dielectric, Lambertian, Metal};`.
4. `src/main.rs`, `scene()` after the metal sphere (after line 70), add the glass sphere:
   ```rust
   world.add(Box::new(Sphere::new(
       Vec3::new(-0.85, -0.25, -1.3),
       0.25,
       Rc::new(Dielectric::new(1.5)),
   )));
   ```
   It mirrors the metal sphere across the centre sphere, sits on the ground, and uses refractive index `1.5`.
5. `src/material.rs`, test module - add `use std::f64::consts::FRAC_1_SQRT_2;` beside `use std::rc::Rc;`, and add the two tests below after `a_metal_reflection_blurred_into_the_surface_is_absorbed`:
   ```rust
   #[test]
   fn a_glass_ray_entering_at_an_angle_bends_toward_the_normal() {
       let material: Rc<dyn Material> = Rc::new(Dielectric::new(1.5));
       let ray = Ray::new(
           Vec3::new(0.0, 0.0, 0.0),
           Vec3::new(FRAC_1_SQRT_2, 0.0, -FRAC_1_SQRT_2),
       );
       let hit = record(&ray, Vec3::new(0.0, 0.0, 1.0), Rc::clone(&material));
       let mut rng = Rng::new(7);
       let (attenuation, scattered) = material
           .scatter(&ray, &hit, &mut rng)
           .expect("glass scatters");
       assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
       let sin_theta = FRAC_1_SQRT_2 / 1.5;
       assert!((scattered.direction.x - sin_theta).abs() < 1e-9);
       assert!(scattered.direction.y.abs() < 1e-9);
       assert!((scattered.direction.z + (1.0 - sin_theta * sin_theta).sqrt()).abs() < 1e-9);
   }

   #[test]
   fn a_glass_ray_inside_past_the_critical_angle_is_reflected() {
       let material: Rc<dyn Material> = Rc::new(Dielectric::new(1.5));
       let angle = 50.0_f64.to_radians();
       let ray = Ray::new(
           Vec3::new(0.0, 0.0, 0.0),
           Vec3::new(angle.sin(), 0.0, angle.cos()),
       );
       let hit = record(&ray, Vec3::new(0.0, 0.0, 1.0), Rc::clone(&material));
       let mut rng = Rng::new(7);
       let (attenuation, scattered) = material
           .scatter(&ray, &hit, &mut rng)
           .expect("glass scatters");
       assert_eq!(attenuation, Colour::new(1.0, 1.0, 1.0));
       assert!((scattered.direction.x - angle.sin()).abs() < 1e-9);
       assert!(scattered.direction.y.abs() < 1e-9);
       assert!((scattered.direction.z + angle.cos()).abs() < 1e-9);
   }
   ```
   The first test enters at 45 degrees, so the refracted ray bends toward the normal to `x = (1 / 1.5) * sin(45)` and `z = -sqrt(1 - x^2)`. The first `next_f64()` for seed 7 is about `0.82`, above the Schlick reflection probability of about `0.04`, so refraction is chosen. The second test starts inside the glass at 50 degrees, above the critical angle of about `41.8` degrees, so total internal reflection is chosen whatever the random value. Do not add a third test.
6. Do not edit `src/hittable.rs`, `src/sphere.rs`, `src/ray.rs`, `src/vec3.rs`, `src/rng.rs`, `src/camera.rs`, `docs/`, `README.md` or `Cargo.toml`.

**Callers / wiring to update:**
- `src/material.rs:33-75` - the new `Dielectric` type and its helpers join the existing materials; the `Material` trait is unchanged.
- `src/main.rs:16` - the `material` import gains `Dielectric`.
- `src/main.rs:54-72` - `scene()` gains the glass sphere. `ray_colour` already scatters through `hit.material` and needs no change.
- No other file names `Dielectric`, constructs `HitRecord` or calls `Sphere::hit`.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; `HitRecord` stays an in-memory value consumed by `ray_colour` and `Material::scatter`.

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - changed: adds `Dielectric` with `new`, `scatter`, `refract` and `schlick`, and two material tests.
- `src/main.rs` - changed: imports `Dielectric` and adds one glass sphere to `scene()`.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded (domain invariants 1 and 3).
- Use only the seeded `Rng`; the Schlick choice consumes one `rng.next_f64()` and no other random source exists (domain invariant 2).
- `Dielectric` reads `hit.front_face` and the ray-facing `hit.normal` and adds no second face flag, no epsilon and no degenerate-ray guard.
- Do not change the `Material` trait, `Lambertian`, `Metal`, `reflect`, `random_unit_vector`, `HitRecord`, `Sphere`, the bounce loop, gamma or the output.
- Do not tint or absorb: glass returns white attenuation. Do not add beer-Lambert absorption, a refractive-index clamp or a colour parameter.
- Do not add a new shape, a new module, a config key or a scene object beyond the one glass sphere.
- Comments and test names state present behaviour and never mention a plan or a phase.

**Tests:**
- New (2 functions, within the REPO-RULES §3a cap):
  - `src/material.rs` - `a_glass_ray_entering_at_an_angle_bends_toward_the_normal`: an outside 45-degree hit returns white attenuation and the Snell-refracted direction.
  - `src/material.rs` - `a_glass_ray_inside_past_the_critical_angle_is_reflected`: an inside 50-degree hit returns white attenuation and the reflected direction.
- Changed/Deleted: none. Budget: 2 added, 0 deleted test functions.
- Fast gate: `~/.cargo/bin/cargo test material`, then `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`. `cargo` is not on `PATH`; call it from `~/.cargo/bin`.
- Conditional gates: rendered image - required, because the scene gains a sphere and a material. Agent renders `~/.cargo/bin/cargo run --release > /tmp/opencode/a2.ppm`, opens the image and confirms the red diffuse centre sphere, the grey ground, the metal sphere and the sky are intact and a fourth sphere left of the centre shows glass refraction and total-internal-reflection shading with no black, striped or garbled pixels. Agent generation - not affected, not run.
- Slow gate (>2 minutes): none; the 200x100 render finishes in seconds.

**User test (acceptance):**
- **Executor:** not required.
- Not required - the material tests and the agent-run rendered-image check prove acceptance. The image check is part of the rendered-image conditional gate above and is not delegated to the user.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/material.rs` holds `Dielectric` with `pub fn new(refractive_index: f64)`, and its `scatter` selects `1.0 / refractive_index` on a front-face hit and `refractive_index` on a back-face hit from `hit.front_face`.
- [ ] `scatter` uses the ray-facing `hit.normal`, applies Snell's law through `refract`, total internal reflection when the refracted sine exceeds 1, and Schlick's approximation otherwise, and returns white attenuation.
- [ ] `scene()` adds one glass sphere at `(-0.85, -0.25, -1.3)` with radius `0.25` and refractive index `1.5`; no other scene object changes.
- [ ] The two named material tests pass, and no existing test changed.
- [ ] The rendered image shows the glass sphere and no black, striped or garbled pixels.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 2 added, 0 deleted test functions.
- [ ] `docs/requirements.md` item 4 is still accurate and no page or comment refers to a plan.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision, tested head SHA, command results, omitted conditional gates with reasons, test-budget line); separate user acceptance was not required.
- [ ] On passing evidence: compress this file into `done/A2-glass.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote A3 and detail it from current code, unless a user gate or the end of the plan stops it.

**Exit:** a `Dielectric` material refracts, reflects on total internal reflection and chooses reflection by Schlick's approximation from the face side, the scene renders one glass sphere, and the fast gate and rendered-image gate pass.
