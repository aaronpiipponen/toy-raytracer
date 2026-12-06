## Phase A2 - Glass

**Status:** active.
**Depends on:** A1, frozen in `done/A1-diffuse-and-metal-materials.md` (head `5d2123a`): the
`Material` trait, `HitRecord` carrying `Rc<dyn Material>` and the outward normal, `Sphere` putting
its material on every record, the 50-bounce render loop and the one seeded `Rng`.
**Scope:** add a `Dielectric` material to `src/material.rs` with a refractive index, recognizing
entering and leaving from the outward normal on `HitRecord` and `ray_in.direction`, applying Snell's
law, total internal reflection and Schlick's approximation, and never attenuating; add one glass
sphere to the scene in `src/main.rs`.
**Gate level:** standard - bounded runtime behaviour in one module plus one scene literal, no durable
state, config, security or data-access seam and no cross-package contract; targeted material tests,
the fast gate and the rendered-image conditional gate are enough.
**Simplicity statement:** this phase handles one glass material and one new scene object. It does not
handle face flags, a `front_face` field, a changed hit normal, texture coordinates, new shapes,
bounding boxes, absorption or tinted glass, sampling or jitter, the command line, PNG output or
progress output. `refractive_index` is a scene literal and is neither validated nor clamped, and the
square root in `refract` relies on the `cannot_refract` branch instead of adding an absolute-value or
near-zero guard. No second scatter path, fallback colour or duplicate material check is added.

**Current state (verified):**
- `src/material.rs:9-12` - `pub trait Material { fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>; }`.
  The return is the attenuation and the scattered ray, or `None` for absorption.
- `src/material.rs:15-30` - `Lambertian { albedo: Colour }` with `new`, always scattering around
  `hit.normal`.
- `src/material.rs:33-54` - `Metal { albedo: Colour, fuzz: f64 }` with `new`, reflecting
  `ray_in.direction.unit()` about `hit.normal` and absorbing a reflection with
  `scattered.dot(hit.normal) <= 0.0`.
- `src/material.rs:57-59` - private `fn reflect(v: Vec3, n: Vec3) -> Vec3 { v - n * (2.0 * v.dot(n)) }`.
- `src/material.rs:62-74` - private `fn random_unit_vector(rng: &mut Rng) -> Vec3` using rejection
  sampling and `rng.next_f64()`.
- `src/material.rs:76-125` - `#[cfg(test)] mod tests` with helper
  `fn hit_with_normal(normal: Vec3) -> HitRecord` (point `Vec3::new(0.0, 0.0, -1.0)`, material
  `Rc::new(Lambertian::new(Colour::new(0.5, 0.5, 0.5)))`) and the three A1 material tests.
- `src/hittable.rs:11-16` - `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub material: Rc<dyn Material> }`;
  `normal` is the outward normal and there is no face flag.
- `src/sphere.rs:44-50` - `normal: (point - self.center) / self.radius`, the outward normal at every
  intersection, including the second root of a ray that starts inside the sphere.
- `src/main.rs:16` - `use material::{Lambertian, Metal};`.
- `src/main.rs:29-45` - `ray_colour` calls `hit.material.scatter(&ray, &hit, rng)` and follows the
  returned ray for at most `MAX_BOUNCES = 50`.
- `src/main.rs:53-71` - `scene()` adds a centre diffuse sphere at `(0.0, 0.0, -1.0)` radius `0.5`, a
  diffuse ground at `(0.0, -100.5, -1.0)` radius `100.0` and a metal sphere at
  `(0.85, -0.25, -1.3)` radius `0.25`.
- `src/main.rs:74-87` - `render` creates one `let mut rng = Rng::new(SEED);` and passes it to every
  `ray_colour` call.
- `src/rng.rs:19-22` - `pub fn next_f64(&mut self) -> f64` returns a value in `0..1`.
- `src/vec3.rs:5-38` - `Vec3` is `Clone, Copy`, with `new`, `dot`, `length`, `unit`; operators include
  `Add`, `Sub`, `Neg`, `Mul<f64>`, `Mul<Vec3>`, `Div<f64>`; `pub type Colour = Vec3`.
- `Cargo.toml` - `[dependencies]` is empty.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/plan-a/done/A1-diffuse-and-metal-materials.md` - the frozen material,
  hit-record, render-loop and seed contracts this phase extends.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/full-plan.md` - the A2 scoped entry and the binding design rule
  that glass uses the outward normal plus the ray direction and adds no face flag; the geometry
  plan's later face-side change is outside this plan.
- `docs/requirements.md` items 1, 4 and 6 and quality item 14 - the glass behaviour, the bounce and
  seed rules, and the gate result this phase must keep true.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - no dependency, reproducible randomness only from
  `src/rng.rs`, single-threaded, no `unsafe`, one concept per module, materials shared as
  `Rc<dyn Material>`.
- `src/material.rs`, `src/hittable.rs`, `src/sphere.rs`, `src/main.rs`, `src/rng.rs` and `src/vec3.rs` -
  the exact signatures and behaviour above; use them unchanged except where this build plan says.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate, the rendered-image conditional gate and its
  command.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the rules for the new doc comments and
  test names.

**Build plan:**
1. `src/material.rs` - add `Dielectric` after the `impl Material for Metal` block and before
   `fn reflect`:
   - `/// Glass that refracts by its refractive index, reflecting past the critical angle and by
     Schlick's approximation otherwise.` `pub struct Dielectric { pub refractive_index: f64 }` with
     `pub fn new(refractive_index: f64) -> Self`.
   - `impl Material for Dielectric` with the existing signature
     `fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>`:
     ```rust
     let unit_direction = ray_in.direction.unit();
     let entering = unit_direction.dot(hit.normal) < 0.0;
     let normal = if entering { hit.normal } else { -hit.normal };
     let refraction_ratio = if entering {
         1.0 / self.refractive_index
     } else {
         self.refractive_index
     };
     let cos_theta = (-unit_direction).dot(normal).min(1.0);
     let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
     let cannot_refract = refraction_ratio * sin_theta > 1.0;
     let direction = if cannot_refract || reflectance(cos_theta, refraction_ratio) > rng.next_f64() {
         reflect(unit_direction, normal)
     } else {
         refract(unit_direction, normal, refraction_ratio)
     };
     Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
     ```
     `normal` is the outward normal when `entering` and its negation when leaving, so it always opposes
     `unit_direction`. No face flag and no change to `HitRecord` or `Sphere::hit`.
2. `src/material.rs` - add two private helpers beside `reflect`:
   - `/// The direction `uv` refracts into when crossing a surface with normal `n`.`
     ```rust
     fn refract(uv: Vec3, n: Vec3, etai_over_etat: f64) -> Vec3 {
         let cos_theta = (-uv).dot(n).min(1.0);
         let r_out_perp = (uv + n * cos_theta) * etai_over_etat;
         let r_out_parallel = n * -(1.0 - r_out_perp.dot(r_out_perp)).sqrt();
         r_out_perp + r_out_parallel
     }
     ```
   - `/// Schlick's approximation of the fraction of light reflected at the angle whose cosine is `cosine`.`
     ```rust
     fn reflectance(cosine: f64, refraction_ratio: f64) -> f64 {
         let r0 = (1.0 - refraction_ratio) / (1.0 + refraction_ratio);
         let r0 = r0 * r0;
         r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
     }
     ```
   Do not add an absolute value or another guard around the `refract` square root. `cannot_refract`
   is true before the square root argument would go negative in the chosen branch.
3. `src/main.rs` - wire the material and the scene object:
   - line 16 becomes `use material::{Dielectric, Lambertian, Metal};`.
   - at the end of `scene()` after the metal sphere, add
     ```rust
     world.add(Box::new(Sphere::new(
         Vec3::new(-0.85, -0.25, -1.3),
         0.25,
         Rc::new(Dielectric::new(1.5)),
     )));
     ```
     The radius `0.25` and centre `y = -0.25` rest the glass on the ground whose top is `y = -0.5`;
     its distance from the centre sphere is greater than the sum of the radii, so the spheres do not
     intersect.
4. `src/material.rs` - add the three tests listed under Tests. Keep the A1 tests and
   `hit_with_normal` as they are.
5. Documentation - no `docs/` page changes. `docs/requirements.md` item 4 already states glass
   refraction, total internal reflection, Schlick selection and no attenuation, and `README.md` does
   not list scene objects, so both stay unchanged. The repository map in
   `AGENT-INSTRUCTIONS/LOCAL/project.md` describes `material.rs` as "the `Material` trait and the
   diffuse and metal materials", which becomes stale. Load the `agent-instructions` skill first,
   because edits under `AGENT-INSTRUCTIONS/` outside `PLANS/` are held otherwise, then change that
   clause to "the `Material` trait and the diffuse, metal and glass materials" and keep the rest of
   the line and file unchanged.

**Callers / wiring to update:**
- `src/main.rs:16` import - add `Dielectric`.
- `src/main.rs:53` `scene()` - add the glass sphere after the metal sphere; keep the existing add
  order.
- `src/main.rs:36` `hit.material.scatter(...)` - unchanged, it now dispatches to `Dielectric` through
  the existing trait object.
- `src/material.rs:76` test module - add three test functions; no existing test changes.
- No other caller of `Material`, `Dielectric`, `reflect` or the test helper exists. `src/hittable.rs`
  and `src/sphere.rs` stay unchanged.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or command-line option. The refractive index
  is the scene literal `1.5` passed to `Dielectric::new` in `scene()`.
- Retained records and their named consumer/owner: none. Nothing is logged, stored or hashed; the
  render returns pixels to `write_ppm` and exits.

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - changed: `Dielectric`, the `refract` and `reflectance` helpers, and three glass tests.
- `src/main.rs` - changed: import `Dielectric` and add the glass sphere to `scene()`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: repository map names the glass material.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add a face flag, `front_face` field or changed hit normal; do not change `HitRecord`,
  `Hittable`, `HittableList` or `Sphere::hit`. Entering is `ray_in.direction.dot(hit.normal) < 0.0`
  against the outward normal the record carries.
- Do not change the `Material` trait signature, the 50-bounce loop in `ray_colour`, the gamma in
  `to_byte`, the PPM writer, the camera or the existing scene objects.
- `Dielectric` always returns attenuation `Colour::new(1.0, 1.0, 1.0)`; do not add a tint, absorption
  colour or albedo.
- All randomness goes through the `Rng` passed into `scatter`; the only new draw is Schlick's one
  `rng.next_f64()` per glass scatter. Never create a second generator, re-seed or use an OS or time
  source.
- No dependency in `Cargo.toml`; standard library only. Single-threaded, no `unsafe`.
- Do not clamp or validate `refractive_index`, and do not special-case an index of one or a zero
  direction; the scene uses `1.5`.
- No second scatter path or per-material branch in `main.rs`; the render loop still knows only
  `Material`. No glass code in `main.rs` beyond constructing the material.
- No sampling, jitter, command line, PNG output, progress output, face sides, texture coordinates,
  new shapes or bounding boxes; A3 and the other plans own those.
- Permanent code comments and docs never mention a plan or phase.
- Do not change `docs/requirements.md` or `README.md`; their statements about glass remain accurate.
  Change only the repository-map clause named in build step 5.

**Tests:**
- New/changed/deleted (maximum 3 new test functions, not a quota; REPO-RULES §3a):
  - `src/material.rs` - `glass_refracts_by_snells_law_when_entering_and_leaving`: one coherent check
    of Snell's law on each side. Entering: `hit_with_normal(Vec3::new(0.0, 0.0, 1.0))`, ray
    `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, -1.0))`, `Rng::new(7)`; assert the
    attenuation is `Vec3::new(1.0, 1.0, 1.0)` and the scattered direction is
    `(0.4714045207910317, 0.0, -0.8819171036881969)`. Leaving: same hit, ray
    `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.6, 0.0, 0.8))`, a fresh `Rng::new(7)`; assert
    the scattered direction is `(0.9, 0.0, 0.4358898943540674)`. Compare each direction with
    `(scattered.direction - expected).length() < 1e-9`. The first `next_f64()` of seed 7 is
    `0.8202466665411988`, above the reflectance at both angles, so both calls refract; state this in a
    test comment.
  - `src/material.rs` - `glass_reflects_past_the_critical_angle`: hit normal
    `Vec3::new(0.0, 0.0, 1.0)`, ray direction `Vec3::new(0.8, 0.0, 0.6)` (leaving, angle above the
    critical angle for index `1.5`), `Rng::new(7)`; assert the attenuation is white and the scattered
    direction is `(0.8, 0.0, -0.6)` within `1e-9`. The reflection branch consumes no random value
    because `cannot_refract` short-circuits.
  - `src/material.rs` - `glass_reflects_when_schlick_exceeds_the_random_draw`: hit normal
    `Vec3::new(0.0, 0.0, 1.0)`, ray direction `Vec3::new(0.6, 0.0, 0.8)` (leaving, below the critical
    angle), `Rng::new(81)` whose first `next_f64()` is `0.0004548483433083339` and is below the
    reflectance `0.0403072`; assert the scattered direction is `(0.6, 0.0, -0.8)` within `1e-9` and
    the attenuation is white.
  - Kept unchanged: `src/material.rs` - `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`,
    `a_metal_with_no_fuzz_reflects_about_the_normal`,
    `a_metal_reflection_into_the_surface_is_absorbed`; `src/sphere.rs` both tests; `src/main.rs` -
    `the_top_row_is_sky`; `src/rng.rs` - `the_same_seed_gives_the_same_sequence`.
  - Deleted: none. Budget: 3 new test functions, 0 deleted.
- Fast gate: `~/.cargo/bin/cargo test material`, `~/.cargo/bin/cargo test`, then
  `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`,
  `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image is required, because the material and the scene changed; run the
  command in `AGENT-INSTRUCTIONS/LOCAL/gates.md`. Agent generation is not affected, not run.
- Slow gate (>2 minutes): none; the small release render finishes in seconds.

**User test (acceptance):**
- **Executor:** agent (all steps run from this worktree with the available tools).
- Rendered image and reproducibility:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a2.ppm` and again
     `~/.cargo/bin/cargo run --release > /tmp/opencode/a2-repeat.ppm`; `cmp /tmp/opencode/a2.ppm /tmp/opencode/a2-repeat.ppm`
     must print nothing (same bytes, requirement 6).
  2. Convert for viewing with a throwaway stdlib script in `/tmp/opencode` (never committed or added
     to the repository): write `/tmp/opencode/ppm2png.py` using only `import struct, sys, zlib` to
     read the `P3` header and pixel integers and write an 8-bit RGB PNG (`IHDR`, `IDAT`, `IEND`;
     `IDAT` is `zlib.compress` of each row prefixed by a zero filter byte, with `zlib.crc32` for the
     chunk checksums); run
     `python3 /tmp/opencode/ppm2png.py /tmp/opencode/a2.ppm /tmp/opencode/a2.png` and open
     `/tmp/opencode/a2.png` with the file-read image viewer.
  3. Expected picture: the sky and ground from A1, the matte red-brown centre sphere and the metal
     sphere on the right, and a small glass sphere on the left resting on the ground. The glass
     sphere shows the scene behind it refracted and inverted, with a bright edge and dark rim where
     total internal reflection sends the ray back inside. The diffuse and metal surfaces stay grainy
     because sampling is still one ray per pixel, and the image has no normal-gradient colours and no
     pure-white blowout.
- If step 2's viewer is unavailable, say so and report the failure instead of claiming the image
  looks right; do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/material.rs` contains `Dielectric { pub refractive_index: f64 }` with `new`, its
      `impl Material for Dielectric`, and the private `refract` and `reflectance` helpers; the
      `Material` trait, `HitRecord` and `Sphere::hit` are unchanged.
- [ ] Entering and leaving come from `ray_in.direction.dot(hit.normal)` against the outward normal;
      no face flag or `front_face` field exists.
- [ ] Glass returns white attenuation, follows Snell's law below the critical angle, reflects on
      total internal reflection and reflects when Schlick's approximation exceeds one `next_f64()`
      draw from the render's single `Rng`.
- [ ] `scene()` holds the glass sphere at `(-0.85, -0.25, -1.3)` radius `0.25` with refractive index
      `1.5`; the other three spheres and the render loop are unchanged.
- [ ] `Cargo.toml` still has no dependency and `src/` has no `unsafe`.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass; two renders with
      the same options are byte-identical.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 added and 0 deleted test functions.
- [ ] `docs/requirements.md` and `README.md` need no wording change and are still accurate; the
      repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names the diffuse, metal and glass
      materials; no page or comment refers to a plan.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision `5d2123a` plus tested head SHA,
      command results, omitted conditional gates with reasons, test-budget line); user test evidence
      is the two-step render check above.
- [ ] On passing evidence: compress this file into `done/A2-glass.md` (frozen contract only) and flip
      the `full-plan.md` A2 row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote A3 and detail it, unless a user
      gate or the end of the plan stops it.

**Exit:** every material is the same trait dispatch, the scene includes a glass sphere, and the
rendered image shows that sphere refracting and internally reflecting the scene while the same seed
still renders identical bytes.
