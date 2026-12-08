## Phase A2 - Glass

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`, commit `10dca72`).
**Scope:** add the `Dielectric` material to `src/material.rs` with Snell refraction, total internal
reflection and Schlick's approximation. Carry this branch's half of the shared hit-record shape from
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`: `HitRecord` gains `front_face`, `Sphere::hit`
makes `normal` face the ray and records the face side from the sphere's own outward normal, and
`Dielectric` reads `front_face` and the ray-facing `normal`. The scene gains one glass sphere and the
repository map names glass. Texture coordinates `u`/`v`, a `HitRecord::new` constructor and all other
shapes stay with the geometry plan.
**Gate level:** standard. The phase changes bounded runtime rendering behavior only, with no durable
state, configuration, migration, security or data-access seam. Targeted material and sphere tests
plus the fast gate, the rendered-image conditional gate and the repository-map update are enough.
**Simplicity statement:** this phase handles one material, the face side it reads and one added
sphere. It accepts the scene's refractive index as a literal and does not validate, clamp or guard it.
It does not handle texture coordinates, a hit-record constructor, new shapes, bounding boxes,
sampling or jitter, a command line, PNG output, progress, or any defensive recovery path. No second
scatter path, duplicate face-side computation or fallback colour is added.

**Current state (verified):**
- `src/material.rs:8-12` - `pub trait Material { fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>; }`.
- `src/material.rs:14-30` - `Lambertian { pub albedo: Colour }`, `Lambertian::new(albedo: Colour) -> Self`, `impl Material` using `hit.normal`.
- `src/material.rs:32-54` - `Metal { pub albedo: Colour, pub fuzz: f64 }`, `Metal::new(albedo: Colour, fuzz: f64) -> Self`, `impl Material` using `reflect(ray_in.direction.unit(), hit.normal)`.
- `src/material.rs:56-58` - `fn reflect(v: Vec3, n: Vec3) -> Vec3 { v - n * (2.0 * v.dot(n)) }`.
- `src/material.rs:60-73` - `fn random_unit_vector(rng: &mut Rng) -> Vec3`.
- `src/material.rs:75-130` - tests module. `fn a_hit(normal: Vec3, material: Rc<dyn Material>) -> HitRecord` at lines 80-87 builds the record with `t`, `point`, `normal` and `material`. Tests at lines 89, 105 and 121.
- `src/hittable.rs:9-16` - `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub material: Rc<dyn Material> }`, not `Copy`.
- `src/hittable.rs:18-46` - `Hittable::hit` and `HittableList::hit`; the list reads `nearest.as_ref().map_or(t_max, |hit| hit.t)`.
- `src/sphere.rs:10-24` - `pub struct Sphere { pub center: Vec3, pub radius: f64, pub material: Rc<dyn Material> }` and `Sphere::new(center: Vec3, radius: f64, material: Rc<dyn Material>) -> Self`.
- `src/sphere.rs:26-52` - `Sphere::hit` computes `let point = ray.at(t);` and returns `HitRecord { t, point, normal: (point - self.center) / self.radius, material: Rc::clone(&self.material) }`.
- `src/sphere.rs:54-81` - tests module with `fn a_material() -> Rc<dyn Material>` and `a_ray_through_the_center_hits_the_near_surface` (line 64), which asserts `hit.normal == Vec3::new(0.0, 0.0, 1.0)`.
- `src/main.rs:14-20` - `use material::{Lambertian, Metal};`, `use rng::Rng;`, `use std::rc::Rc;`.
- `src/main.rs:53-71` - `scene()` adds the centre diffuse sphere, the ground diffuse sphere and the metal sphere, in that order.
- `src/main.rs:27-45` - `ray_colour` calls `hit.material.scatter(&ray, &hit, rng)` and knows only `Material`.
- `src/vec3.rs:54-59` - `impl Neg for Vec3`; `src/vec3.rs:61-66` - `impl Mul<f64> for Vec3`, so write `n * cos_theta`, never `cos_theta * n`.
- `src/vec3.rs:82` - `pub type Colour = Vec3;`.
- `src/ray.rs:5-18` - `#[derive(Clone, Copy, Debug)] pub struct Ray { pub origin: Vec3, pub direction: Vec3 }`, `Ray::new(origin, direction)` and `Ray::at(t)`.
- `src/rng.rs:3-23` - `Rng::new(seed: u64)`, `next_u64(&mut self) -> u64`, `next_f64(&mut self) -> f64` in 0..1.
- `Cargo.toml` - `[dependencies]` is empty.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md` - the settled shared shape. On this branch `HitRecord` gains only `front_face` and `Sphere::hit` faces the normal. Do not add `u`, `v` or `HitRecord::new`; the release merges the constructor.
- `docs/requirements.md` items 1, 4 and 7 - bounce/attenuation, glass refraction and total internal reflection with Schlick, and the face-side rule (`normal` always points against the ray).
- `src/material.rs`, `src/hittable.rs`, `src/sphere.rs`, `src/main.rs`, `src/vec3.rs`, `src/ray.rs`, `src/rng.rs` - the exact signatures above. Add nothing beyond the build plan.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - no dependency, reproducible randomness from `src/rng.rs` under a fixed seed, single-threaded, no `unsafe`, materials shared as `Rc<dyn Material>`, one concept per module.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image conditional gate command.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the new doc comments, the module header and the test names.

**Build plan:**
1. `src/hittable.rs` - add the face side to the record:
   - `HitRecord` becomes `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub material: Rc<dyn Material>, pub front_face: bool }`.
   - Replace the doc comment with `/// Where a ray hit a surface: the distance along the ray, the point, the normal that faces the ray, the object's material, and whether the ray hit the front face.`
   - No new import and no constructor. Do not add `u` or `v`.
2. `src/sphere.rs` - face the normal and record the side. In `Sphere::hit`, replace the returned literal with:
   ```rust
   let outward_normal = (point - self.center) / self.radius;
   let front_face = ray.direction.dot(outward_normal) < 0.0;
   let normal = if front_face { outward_normal } else { -outward_normal };
   Some(HitRecord {
       t,
       point,
       normal,
       material: Rc::clone(&self.material),
       front_face,
   })
   ```
   `front_face` is true when the ray comes from outside the sphere. This branch adds no `u`/`v` and no constructor.
3. `src/material.rs` - add the glass material after `Metal` and before the private `reflect` helper:
   - `/// A glass surface with a refractive index: it refracts by Snell's law and reflects by Schlick's approximation.` `pub struct Dielectric { pub refraction_index: f64 }` with `/// The refractive index of the glass.` on the field, and `pub fn new(refraction_index: f64) -> Self { Dielectric { refraction_index } }`.
   - `impl Material for Dielectric` with `fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>`:
     ```rust
     let attenuation = Colour::new(1.0, 1.0, 1.0);
     let ratio = if hit.front_face {
         1.0 / self.refraction_index
     } else {
         self.refraction_index
     };
     let unit_direction = ray_in.direction.unit();
     let cos_theta = (-unit_direction).dot(hit.normal).min(1.0);
     let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
     let cannot_refract = ratio * sin_theta > 1.0;
     let direction = if cannot_refract || reflectance(cos_theta, ratio) > rng.next_f64() {
         reflect(unit_direction, hit.normal)
     } else {
         refract(unit_direction, hit.normal, ratio)
     };
     Some((attenuation, Ray::new(hit.point, direction)))
     ```
     Glass never absorbs, never attenuates and reads the face side only from `hit.front_face`.
   - Two private helpers beside `reflect`:
     ```rust
     /// The direction a ray bends to when it crosses a surface with the given index ratio.
     fn refract(uv: Vec3, n: Vec3, ratio: f64) -> Vec3 {
         let cos_theta = (-uv).dot(n).min(1.0);
         let r_out_perp = (uv + n * cos_theta) * ratio;
         let r_out_parallel = n * -(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt();
         r_out_perp + r_out_parallel
     }

     /// Schlick's approximation of the fraction of light reflected at the given cosine.
     fn reflectance(cosine: f64, ratio: f64) -> f64 {
         let r0 = ((1.0 - ratio) / (1.0 + ratio)).powi(2);
         r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
     }
     ```
   - Update the tests module (`a_hit` and the three existing tests) as described in Tests. Do not add a second `reflect`.
4. `src/main.rs` - add the glass sphere and its import:
   - change `use material::{Lambertian, Metal};` to `use material::{Dielectric, Lambertian, Metal};`.
   - at the end of `scene()`, after the metal sphere, add:
     ```rust
     world.add(Box::new(Sphere::new(
         Vec3::new(-0.85, -0.25, -1.3),
         0.25,
         Rc::new(Dielectric::new(1.5)),
     )));
     ```
     The existing centre, ground and metal spheres keep their positions, radii and materials unchanged. The glass sphere mirrors the metal sphere across the view centre, rests on the ground at y = -0.5 under its radius 0.25, and does not intersect the centre sphere.
   - No other change to `ray_colour`, `render`, `to_byte`, `write_ppm` or `main`.
5. `AGENT-INSTRUCTIONS/LOCAL/project.md` - repository map. Load the `my-workflow` skill first, because edits under `AGENT-INSTRUCTIONS/` outside `PLANS/` are held otherwise. Change the `src/` line's material entry from `material.rs` (the `Material` trait and the diffuse and metal materials) to `material.rs` (the `Material` trait and the diffuse, metal and glass materials). Keep the rest of the line and file unchanged.
6. Tests - add the three new tests and adapt the existing ones below. No other test change.

**Callers / wiring to update:**
- `src/sphere.rs:45-50` `Sphere::hit` - the only constructor of `HitRecord` in the tree; it gains `front_face` and the ray-facing `normal`. It serves `HittableList::hit` in `src/hittable.rs:40`, which is the only caller.
- `src/material.rs:80-87` `a_hit` - the only test-side `HitRecord` constructor; it gains `front_face`.
- `src/main.rs:53-71` `scene()` - the only call site that can add the glass sphere. `src/main.rs:36` is the only caller of `Material::scatter`, and it needs no change because `Dielectric` implements the existing trait.
- No other site constructs `HitRecord` or calls `Sphere::hit` or `Material::scatter`. The three existing `Sphere::new` calls in `scene()` keep their signature and change only by the added glass call.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or CLI option. The refractive index 1.5 is a scene literal in `scene()`, like the albedo and fuzz literals.
- Retained records and their named consumer/owner: none. Nothing is logged, stored or hashed; the render returns pixels to `write_ppm` and exits.

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - changed: adds `Dielectric`, `refract` and `reflectance`; test helper and tests updated.
- `src/hittable.rs` - changed: `HitRecord` gains `front_face` and a ray-facing normal in its doc comment.
- `src/sphere.rs` - changed: `Sphere::hit` derives `front_face` from the outward normal and returns the ray-facing normal; one test adapted and one test added.
- `src/main.rs` - changed: imports `Dielectric` and adds the glass sphere to `scene()`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: repository map names the glass material.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only (`std::rc::Rc`, `f64::powi`). Single-threaded, no `unsafe`.
- All randomness goes through the one `Rng` in `render`; `Dielectric` draws only `rng.next_f64()`. Never call an OS or time source, never re-seed, never add a second generator.
- `HitRecord` gains only `front_face` on this branch. Do not add `u`, `v`, `HitRecord::new`, texture coordinates, or a second constructor. The geometry plan owns those.
- Compute the face side only in `Sphere::hit`. `Dielectric` reads `hit.front_face` and the ray-facing `hit.normal`; it never re-derives the side from the normal, and no material carries its own face flag.
- Glass does not attenuate: attenuation stays `Colour::new(1.0, 1.0, 1.0)`.
- Do not change the existing centre, ground and metal spheres; only add the glass sphere.
- Do not validate, clamp or guard `refraction_index`, `cos_theta`, `sin_theta` or the discards. The formulas above are the whole behaviour.
- No second scatter path, per-material special case or `main.rs` change beyond the scene and the import. The render loop still knows only `Material`.
- No new object type, bounding box, sampling or jitter, command line, PNG writer or progress output. A3 and the output plan own those.
- Permanent code comments and docs never mention a plan or phase. `docs/requirements.md` and `README.md` are already accurate and stay unchanged.

**Tests:**
- New/changed/deleted, within the REPO-RULES §3a cap of three new test functions:
  - New: `src/material.rs` - `a_glass_ray_beyond_the_critical_angle_is_reflected`: `Dielectric::new(1.5)`, `a_hit` replaced by a record with `front_face: false` and normal `Vec3::new(0.0, 0.0, 1.0)`, incoming direction `Vec3::new(3.0_f64.sqrt() / 2.0, 0.0, -0.5)` at 60 degrees incidence inside the glass, `Rng::new(7)`. Assert the attenuation equals white and the scattered direction equals `Vec3::new(3.0_f64.sqrt() / 2.0, 0.0, 0.5)` component-wise within `1e-9`. Total internal reflection makes this deterministic; the random draw is not reached.
  - New: `src/material.rs` - `a_glass_ray_entering_at_an_angle_bends_towards_the_normal`: `Dielectric::new(1.5)`, `front_face: true`, normal `Vec3::new(0.0, 0.0, 1.0)`, incoming direction `Vec3::new(2.0_f64.sqrt() / 2.0, 0.0, -2.0_f64.sqrt() / 2.0)` at 45 degrees, `Rng::new(7)`. Assert the attenuation equals white and the scattered direction equals `Vec3::new(0.4714045207910317, 0.0, -0.8819171036881969)` within `1e-9`. This proves the Snell bend and the entering ratio `1.0 / 1.5`. The first `next_f64` for seed 7 is about `0.8202`, above Schlick's reflectance of about `0.042` at this angle, so the ray refracts deterministically.
  - New: `src/sphere.rs` - `a_ray_from_inside_hits_the_inner_face_with_a_ray_facing_normal`: `Sphere::new(Vec3::new(0.0, 0.0, -2.0), 0.5, a_material())`, ray origin `Vec3::new(0.0, 0.0, -2.0)` and direction `Vec3::new(0.0, 0.0, 1.0)`. Assert `hit.t` is about `0.5`, `hit.front_face` is `false`, and `hit.normal` equals `Vec3::new(0.0, 0.0, -1.0)`.
  - Adapted: `src/sphere.rs` - `a_ray_through_the_center_hits_the_near_surface`: keep the existing assertions and add `assert!(hit.front_face);` so the outside path is proven too.
  - Adapted: `src/material.rs` - the `a_hit` helper adds `front_face: true` to its literal, and the three existing tests keep their bodies. The new inside-face material test builds its record through a second small helper next to `a_hit` that sets `front_face: false`, for example `fn an_inside_hit(normal: Vec3, material: Rc<dyn Material>) -> HitRecord { HitRecord { front_face: false, ..a_hit(normal, material) } }`.
  - Kept unchanged: `src/main.rs` - `the_top_row_is_sky`; `src/rng.rs` - `the_same_seed_gives_the_same_sequence`.
  - Budget: 3 new test functions (the §3a maximum, not a quota), 0 deleted, 1 existing test adapted. No other test is added.
- Fast gate: `~/.cargo/bin/cargo test material`, `~/.cargo/bin/cargo test sphere`, then `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image - required, because the scene and a material changed. Agent generation - not affected, not run.
- Slow gate (>2 minutes): none; the 200x100 release render finishes in seconds.

**Acceptance test:**
- **Executor:** agent (all steps run from this worktree with the available tools).
1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a2.ppm` and again
   `~/.cargo/bin/cargo run --release > /tmp/opencode/a2-repeat.ppm`; `cmp /tmp/opencode/a2.ppm /tmp/opencode/a2-repeat.ppm` must print nothing (same bytes, requirement 6).
2. Convert for viewing with the throwaway stdlib script `/tmp/opencode/ppm2png.py`, which exists in this environment: `test -f /tmp/opencode/ppm2png.py && python3 /tmp/opencode/ppm2png.py /tmp/opencode/a2.ppm /tmp/opencode/a2.png`, then open `/tmp/opencode/a2.png` with the file-read image viewer. If the script is missing, write an equivalent one-off converter in `/tmp/opencode` with the standard library (parse the `P3` header and pixel integers, write an 8-bit RGB PNG with `IHDR`, an `IDAT` chunk holding `zlib.compress` of each row prefixed by a zero filter byte, and `IEND`, with CRC via `zlib.crc32`) and run it with the same arguments. Never commit the script or add it to the repository.
3. Expected picture: the A1 image is unchanged except for the new sphere. The matte red-brown centre sphere, the grey ground and the metal sphere on the right keep their look. A small clear glass sphere appears on the left, resting on the ground. The sky and ground seen through it are shifted and bent near its rim, the rim is brighter than its centre, and it neither shows a flat grey disc nor a black hole. No pure-white blowout and no black speckles.
- If step 2's viewer is unavailable, say so and report the failure instead of claiming the image looks right; do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/material.rs` has `Dielectric` with Snell refraction, total internal reflection and Schlick's approximation, plus only the `refract` and `reflectance` helpers beside the existing `reflect` and `random_unit_vector`.
- [ ] `HitRecord` has exactly the A1 fields plus `front_face`; it has no `u`, `v`, constructor or second face field, and it is not `Copy`.
- [ ] `Sphere::hit` sets `front_face = ray.direction.dot(outward_normal) < 0.0` and returns the normal that faces the ray; `Dielectric` reads both and re-derives neither.
- [ ] The scene has exactly one added glass sphere and the three A1 spheres are unchanged.
- [ ] `Cargo.toml` still has no dependency and `src/` has no `unsafe`; all randomness still comes from the single `Rng` seeded with `SEED`.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass; two renders of the same code produce identical bytes.
- [ ] Test budget respected (REPO-RULES §3a); the receipt reports 3 added, 0 deleted and 1 adapted test function.
- [ ] `docs/requirements.md` and `README.md` are still accurate and unchanged; the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names the glass material; no page or comment refers to a plan.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision plus tested head SHA, command results, omitted conditional gates with reasons, test-budget line); the acceptance steps above are its image evidence.
- [ ] On passing evidence: compress this file into `phases/done/A2-glass.md` (frozen contract only) and flip the `full-plan.md` A2 row to `done`.

**Exit:** a glass sphere refracts the scene through its rim and reflects at total internal reflection, every material reads the ray-facing normal, the rendered image shows a clear glass sphere on the left beside the unchanged matte and metal spheres, and the gates are green.
