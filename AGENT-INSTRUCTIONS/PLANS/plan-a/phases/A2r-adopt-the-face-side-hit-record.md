## Phase A2r - Adopt the face-side hit record

**Status:** active.
**Depends on:** A1 (`done/A1-diffuse-and-metal-materials.md`) and B1's done contract from the geometry
plan. The settled design is `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`.
**Scope:** bring B1's face-side record onto plan-a's branch on top of A1's material field. `HitRecord`
gains `front_face`, `u` and `v`, its `normal` always faces against the ray, and
`HitRecord::new(ray, t, point, outward_normal, u, v, material)` becomes the only constructor.
`Sphere::hit` builds through it and derives (u, v) from latitude and longitude. The material tests
build their records through the constructor. The phase adds no material, no glass, no new shape, no
scene change and no bounding box.
**Gate level:** standard - the hit record contract and `Sphere::hit` change runtime behaviour that
every material consumes, with no durable state, configuration or security seam. Targeted tests, the
fast gate and the rendered-image conditional gate are enough.
**Simplicity statement:** the constructor flips the normal against the ray and does nothing else;
there is no second face flag, no normal renormalisation, no epsilon, no degenerate-hit handling and no
second construction path. The phase touches only the shapes and tests that exist on this branch; the
plane and the triangle arrive through the geometry plan. It deletes the direct `HitRecord` struct
literal in `Sphere::hit` and the direct literal in the material test helper.

**Current state (verified):**
- `src/hittable.rs:1-7` - header and the existing imports `std::rc::Rc`, `crate::material::Material`,
  `crate::ray::Ray` and `crate::vec3::Vec3`; the record already needs `Rc` and `Material`, so the
  import block is unchanged by this phase.
- `src/hittable.rs:9-16` - `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3,
  pub material: Rc<dyn Material> }` with no derive, because it already holds an `Rc`.
- `src/hittable.rs:18-20` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) ->
  Option<HitRecord>; }`; unchanged by this phase.
- `src/hittable.rs:23-45` - `HittableList` with `pub fn add(&mut self, object: Box<dyn Hittable>)`;
  `hit` reads the nearest distance through `nearest.as_ref().map_or(t_max, |hit| hit.t)`, so it already
  works while `HitRecord` is not `Copy`.
- `src/sphere.rs:1-8` - `use std::rc::Rc;` and the `HitRecord`, `Material`, `Ray`, `Vec3` imports; no
  `PI` import.
- `src/sphere.rs:10-24` - `pub struct Sphere { pub center: Vec3, pub radius: f64, pub material:
  Rc<dyn Material> }` and `pub fn new(center, radius, material) -> Self`.
- `src/sphere.rs:26-52` - `impl Hittable for Sphere::hit` builds a struct literal
  `HitRecord { t, point, normal: (point - self.center) / self.radius, material:
  Rc::clone(&self.material) }`; it has no face side and no texture coordinates.
- `src/sphere.rs:54-86` - two tests, `a_ray_through_the_center_hits_the_near_surface` and
  `a_ray_beside_the_sphere_misses`, each calling `Sphere::new` with a `Lambertian`.
- `src/material.rs:77-137` - the test module; `fn record(normal: Vec3, material: Rc<dyn Material>) ->
  HitRecord` at lines 83-90 builds a struct literal, and the three tests `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`,
  `a_metal_with_no_fuzz_reflects_about_the_normal` and `a_metal_reflection_into_the_surface_is_absorbed`
  use it.
- `src/material.rs:59-61` - `fn reflect(v: Vec3, n: Vec3) -> Vec3`; `src/material.rs:63-75` -
  `fn random_unit_vector(rng: &mut Rng) -> Vec3`. Their behaviour does not change.
- `src/main.rs:29-46` - `ray_colour` reads `hit.normal` and calls `hit.material.scatter`; it does not
  read `front_face`, `u` or `v`. `src/main.rs:54-72` - `scene()` holds the three A1 spheres; it does not
  change.
- `docs/requirements.md` items 7 and 8 already state the face side, the ray-facing normal and the
  (u, v) rule, so no documentation page changes.
- `../plan-b/src/hittable.rs` and `../plan-b/src/sphere.rs` hold B1's done implementation: the
  six-argument `HitRecord::new`, the ray-facing normal and the latitude/longitude (u, v). They are the
  source for this adoption, but plan-a copies no file and takes no material from the geometry plan.

**Read first (do not invent):**
- `src/hittable.rs` - whole file: the record, `Hittable` and `HittableList` as they are.
- `src/sphere.rs` - whole file: the model `hit` implementation and its tests.
- `src/material.rs` - the trait, `reflect`, `random_unit_vector` and the test module; the scatter
  behaviour stays as it is.
- `src/main.rs` - `ray_colour`, `scene` and `render`; they must keep compiling unchanged.
- `src/ray.rs` - `Ray.direction` is unnormalised and `Ray::at`; the constructor uses only its dot
  product with the outward normal.
- `../plan-b/src/hittable.rs` and `../plan-b/src/sphere.rs` - B1's exact constructor and
  latitude/longitude mapping to adopt.
- `../plan-b/AGENT-INSTRUCTIONS/PLANS/plan-b/done/B1-face-side-and-texture-coordinates.md` - the
  frozen face-side contract.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` - the target union record and the rules for
  this plan.
- `docs/requirements.md` items 7 and 8 - the behaviour this phase makes real on this branch.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - no dependency, single-threaded, no `unsafe`; one
  concept per module; every module starts with a `//!` line.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image conditional gate.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for doc comments and
  test names.

**Build plan:**
1. `src/hittable.rs`, imports and record - keep the four existing imports at lines 3-7
   (`use std::rc::Rc;`, `use crate::material::Material;`, `use crate::ray::Ray;`,
   `use crate::vec3::Vec3;`) exactly as they are; no import changes. Replace the doc comment and
   struct with:
   - the doc comment `/// Where a ray hit a surface: the distance along the ray, the point, the normal
     /// that faces against the ray, the face side, the texture coordinates and the material of the
     /// surface.`
   - `pub struct HitRecord` with these fields in this order, and each `#[allow(dead_code)]` on the
     line above its field:

     ```rust
     pub struct HitRecord {
         pub t: f64,
         pub point: Vec3,
         pub normal: Vec3,
         #[allow(dead_code)]
         pub front_face: bool,
         #[allow(dead_code)]
         pub u: f64,
         #[allow(dead_code)]
         pub v: f64,
         pub material: Rc<dyn Material>,
     }
     ```

     Keep no `derive`: the record holds an `Rc`. The three `#[allow(dead_code)]` attributes are
     required because non-test code does not read `front_face`, `u` or `v` until A2 and later phases;
     remove none of them here. `point`, `normal`, `material` and `t` are read and carry no attribute.
2. `src/hittable.rs`, add the constructor before `pub trait Hittable`:

   ```rust
   impl HitRecord {
       /// Build a hit record whose normal faces against the ray, carrying the face side, the texture
       /// coordinates and the material of the surface.
       pub fn new(
           ray: &Ray,
           t: f64,
           point: Vec3,
           outward_normal: Vec3,
           u: f64,
           v: f64,
           material: Rc<dyn Material>,
       ) -> Self {
           let front_face = ray.direction.dot(outward_normal) < 0.0;
           let normal = if front_face {
               outward_normal
           } else {
               -outward_normal
           };
           HitRecord {
               t,
               point,
               normal,
               front_face,
               u,
               v,
               material,
           }
       }
   }
   ```

   The argument order is exactly `(ray, t, point, outward_normal, u, v, material)`, the target from the
   shared design. `Hittable` and `HittableList` stay byte-for-byte unchanged.
3. `src/sphere.rs`, imports - add `use std::f64::consts::PI;` above `use std::rc::Rc;`.
4. `src/sphere.rs`, `Sphere::hit` - replace the block from `let point = ray.at(t);` through the struct
   literal with:

   ```rust
   let point = ray.at(t);
   let outward_normal = (point - self.center) / self.radius;
   let theta = (-outward_normal.y).acos();
   let phi = (-outward_normal.z).atan2(outward_normal.x) + PI;
   let u = phi / (2.0 * PI);
   let v = theta / PI;
   Some(HitRecord::new(
       ray,
       t,
       point,
       outward_normal,
       u,
       v,
       Rc::clone(&self.material),
   ))
   ```

   This is B1's latitude/longitude mapping computed from the outward normal, so the same surface point
   gets the same coordinates from either side.
5. `src/sphere.rs`, existing test `a_ray_through_the_center_hits_the_near_surface` - add
   `assert!(hit.front_face);` after the `hit.t` assertion, keeping the existing normal assertion. Do
   not otherwise change the test.
6. `src/sphere.rs`, tests module - add the two test functions below after
   `a_ray_through_the_center_hits_the_near_surface`:

   ```rust
   #[test]
   fn a_ray_from_inside_the_sphere_hits_the_back_face() {
       let sphere = Sphere::new(
           Vec3::new(0.0, 0.0, -2.0),
           0.5,
           Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
       );
       let ray = Ray::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 1.0));
       let hit = sphere
           .hit(&ray, 0.001, f64::INFINITY)
           .expect("the ray hits");
       assert!((hit.t - 0.5).abs() < 1e-9);
       assert!(!hit.front_face);
       assert_eq!(hit.normal, Vec3::new(0.0, 0.0, -1.0));
   }

   #[test]
   fn the_near_surface_has_texture_coordinates_from_latitude_and_longitude() {
       let sphere = Sphere::new(
           Vec3::new(0.0, 0.0, -2.0),
           0.5,
           Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))),
       );
       let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
       let hit = sphere
           .hit(&ray, 0.001, f64::INFINITY)
           .expect("the ray hits");
       assert!((hit.u - 0.25).abs() < 1e-9);
       assert!((hit.v - 0.5).abs() < 1e-9);
   }
   ```
7. `src/material.rs`, test helper - replace `fn record(normal: Vec3, material: Rc<dyn Material>) ->
   HitRecord` and its struct literal with:

   ```rust
   fn record(ray: &Ray, outward_normal: Vec3, material: Rc<dyn Material>) -> HitRecord {
       HitRecord::new(
           ray,
           1.0,
           Vec3::new(0.0, 0.0, -1.0),
           outward_normal,
           0.0,
           0.0,
           material,
       )
   }
   ```
8. `src/material.rs`, first two tests - construct the ray before the record and call the new helper:
   `let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));` then
   `let hit = record(&ray, Vec3::new(0.0, 0.0, 1.0), Rc::clone(&material));`. The rest of each test,
   including the assertions, stays as it is.
9. `src/material.rs`, third test - replace `a_metal_reflection_into_the_surface_is_absorbed` with:
   ```rust
   #[test]
   fn a_metal_reflection_blurred_into_the_surface_is_absorbed() {
       let material: Rc<dyn Material> = Rc::new(Metal::new(Colour::new(0.8, 0.8, 0.8), 1.0));
       let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, -0.001));
       let hit = record(&ray, Vec3::new(0.0, 0.0, 1.0), Rc::clone(&material));
       let mut rng = Rng::new(7);
       assert!(material.scatter(&ray, &hit, &mut rng).is_none());
   }
   ```
   The grazing ray keeps the stored normal at `(0, 0, 1)` and its reflection at a cosine of about
   `0.001`; the unit fuzz adds the first accepted random unit vector from seed 7, whose z is about
   `-0.490`, so the scattered direction points into the surface and the material absorbs it. The old
   test used an outward normal that the constructor now flips, so its zero-fuzz scenario is no longer
   reachable and is replaced by this fuzz case. Do not add a second absorption test.
10. Do not edit `src/main.rs`, `src/ray.rs`, `src/vec3.rs`, `src/rng.rs`, `src/camera.rs`, `docs/` or
    `Cargo.toml`. Confirm by grep that the only `HitRecord {` literal left is inside
    `HitRecord::new` and every record comes from `HitRecord::new`.

**Callers / wiring to update:**
- `src/hittable.rs:9-16` - the record gains `front_face`, `u` and `v` and keeps the material field.
- `src/hittable.rs:18-20` - `HitRecord::new` is added; it is the only constructor.
- `src/sphere.rs:26-52` - `Sphere::hit` computes (u, v) and calls `HitRecord::new`.
- `src/sphere.rs:54-86` - one test gains a face-side assertion, two tests are added.
- `src/material.rs:83-136` - the helper and the three tests build through `HitRecord::new`; the two
  scattering tests keep their assertions and the absorption test changes as stated.
- `src/hittable.rs:23-45` - `HittableList` needs no edit; it already reads the nearest distance
  through `as_ref()`.
- `src/main.rs:29-72` - no edit; `ray_colour` keeps reading `hit.normal` and the material, and `scene`
  keeps its three spheres.
- No other file constructs `HitRecord` or calls `Sphere::hit` (verified across `src/`).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; `HitRecord` stays an in-memory value consumed
  by `ray_colour`, `Material::scatter` and `HittableList::hit`.

**Touched files:**
<!-- touched-files:start -->
- `src/hittable.rs` - changed: the record gains `front_face`, `u` and `v`, and `HitRecord::new` is added with the ray-facing normal and the material argument.
- `src/sphere.rs` - changed: `Sphere::hit` computes latitude/longitude (u, v) and calls `HitRecord::new`; the tests gain a face-side assertion and two new tests.
- `src/material.rs` - changed: the test helper and the three tests build records through `HitRecord::new`; the absorption test uses a fuzzed grazing hit.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded (domain invariants 1 and 3).
- `HitRecord::new` is the only constructor. Do not construct `HitRecord` with a struct literal
  anywhere except inside `HitRecord::new`, do not add a second helper and do not duplicate the
  face-side logic in a shape.
- Do not add a second face flag, an epsilon, a normal renormalisation or a degenerate-ray guard; the
  ray direction and the outward normal are used as given.
- `HitRecord` must not derive `Copy`, `Clone` or `Debug`; it holds an `Rc` and the material trait is
  not `Debug`.
- Do not change the `Material` trait, `Lambertian`, `Metal`, `reflect`, `random_unit_vector`, the
  bounce loop, the scene or the output. A2 adds glass; A2r adds no material.
- Do not create `plane.rs`, `triangle.rs`, a plane or a triangle, and do not copy anything from the
  geometry worktree; B2 owns those shapes on its branch.
- Do not touch `docs/`, `README.md` or another plan's files. Requirements items 7 and 8 already
  describe this behaviour.
- Comments and test names state present behaviour and never mention a plan or a phase.

**Tests:**
- New (2 functions, within the REPO-RULES §3a cap):
  - `src/sphere.rs` - `a_ray_from_inside_the_sphere_hits_the_back_face`: a ray leaving the centre hits
    at `t` about `0.5`, `front_face` is false and the stored normal is `(0, 0, -1)`.
  - `src/sphere.rs` - `the_near_surface_has_texture_coordinates_from_latitude_and_longitude`: the
    front hit at `z = -1.5` records `u` about `0.25` and `v` about `0.5`.
- Changed: `src/sphere.rs` - `a_ray_through_the_center_hits_the_near_surface` gains a `front_face`
  assertion. `src/material.rs` - `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`
  and `a_metal_with_no_fuzz_reflects_about_the_normal` build through the constructor with unchanged
  assertions; `a_metal_reflection_into_the_surface_is_absorbed` becomes
  `a_metal_reflection_blurred_into_the_surface_is_absorbed` with the fuzzed grazing hit above. Deleted: 0.
  Budget: 2 new, 4 changed, 0 deleted test functions.
- Fast gate: `~/.cargo/bin/cargo test sphere`, `~/.cargo/bin/cargo test material`, then
  `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo clippy -- -D warnings`,
  `~/.cargo/bin/cargo fmt --check`, `git diff --check`. `cargo` is not on `PATH`; call it from
  `~/.cargo/bin`.
- Conditional gates: rendered image - required, because the hit record and `Sphere::hit` feed the
  scene and materials; agent renders `~/.cargo/bin/cargo run --release > /tmp/opencode/a2r.ppm` and
  confirms the image still shows the A1 scene (red diffuse centre sphere, grey ground, metal sphere and
  sky) with no black, striped or garbled pixels. Because the scene and every material are unchanged and
  no back face is visible, the image is byte-identical to a render at the phase base revision. Agent
  generation - not affected, not run.
- Slow gate (>2 minutes): none; the 200x100 render finishes in seconds.

**User test (acceptance):**
- **Executor:** not required.
- Not required - the fast gate and the agent-run rendered-image check prove acceptance. The image
  check is part of the rendered-image conditional gate above and is not delegated to the user.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `HitRecord` holds `t`, `point`, a normal that faces the ray, `front_face`, `u`, `v` and
  `material: Rc<dyn Material>`, and does not derive `Copy`.
- [ ] `HitRecord::new(ray, t, point, outward_normal, u, v, material)` is the only constructor and sets
  `front_face = ray.direction.dot(outward_normal) < 0.0` and the ray-facing normal.
- [ ] `Sphere::hit` derives (u, v) from latitude and longitude and passes a clone of its material to
  the constructor; no struct literal remains in `src/sphere.rs`.
- [ ] The material test helper and all three material tests build through `HitRecord::new`.
- [ ] The rendered image is unchanged and shows no black, striped or garbled pixels.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 2 added, 4 changed, 0 deleted test
  functions.
- [ ] `docs/requirements.md` items 7 and 8 are still accurate and no page or comment refers to a plan.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision, tested head SHA, command results,
  omitted conditional gates with reasons, test-budget line); separate user acceptance was not required.
- [ ] On passing evidence: compress this file into `done/A2r-adopt-the-face-side-hit-record.md` (frozen
  contract only) and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote A2 and detail it from current code
  against the shared design, unless a user gate or the end of the plan stops it.

**Exit:** every hit on plan-a's branch records its face side, (u, v) and its material through
`HitRecord::new`, `Sphere::hit` uses the latitude/longitude mapping, the existing tests and gates stay
green, and the rendered image is unchanged.
