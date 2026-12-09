## Phase A2 - Glass

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`).
**Scope:** add `Dielectric` to `src/material.rs`: Snell's law refraction, total internal reflection,
and Schlick's approximation for the reflection choice, with no attenuation. The entering/leaving
test uses the outward normal already on `HitRecord` and the incoming ray's direction. Add one glass
sphere to `scene()` in `src/main.rs` and update the repository map. No change to `HitRecord`,
`Sphere`, the bounce loop, the output or the product pages.
**Gate level:** standard - one new material with bounded runtime behaviour and a scene entry, no
durable state, config, security or data-access seam; targeted material tests, the fast gate and the
rendered-image conditional gate are enough.
**Simplicity statement:** this phase handles one glass material with a constant refractive index and
one glass sphere. It does not handle dispersion, absorption, tinting, nested glass, roughness,
thin-film interference, a face flag, texture coordinates, new shapes, bounding boxes, sampling or
jitter, or any output or command-line change. The refractive index is a scene literal; it is not
validated or clamped. A zero-length ray direction or a physically unsupported index is left to raise
a clear arithmetic result rather than a fallback branch. No second normal, scatter path or random
source is added.

**Current state (verified):**
- `src/material.rs:8-15` - `pub trait Material` with
  `fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>`.
- `src/material.rs:17-34` - `Lambertian { pub albedo: Colour }` and `Lambertian::new`.
- `src/material.rs:36-59` - `Metal { pub albedo: Colour, pub fuzz: f64 }`, `Metal::new`, and its
  `scatter`.
- `src/material.rs:61-63` - private `fn reflect(v: Vec3, n: Vec3) -> Vec3`; it is reused by glass.
- `src/material.rs:65-77` - private `fn random_unit_vector(rng: &mut Rng) -> Vec3`.
- `src/material.rs:79-141` - tests for the diffuse and metal materials.
- `src/hittable.rs:9-16` - `HitRecord { pub t, pub point, pub normal, pub material: Rc<dyn Material> }`;
  `normal` is the shape's **outward** normal and there is no face flag.
- `src/hittable.rs:18-21` - `Hittable::hit(&self, ray, t_min, t_max) -> Option<HitRecord>`.
- `src/hittable.rs:23-46` - `HittableList` and its `hit`; unchanged by this phase.
- `src/sphere.rs:26-52` - `Sphere::hit` returns
  `normal: (point - self.center) / self.radius`, the outward normal; unchanged by this phase.
- `src/main.rs:11-20` - imports, including `use material::{Lambertian, Metal};` and `use std::rc::Rc;`.
- `src/main.rs:22-25` - `WIDTH`, `HEIGHT`, `SEED = 7`, `MAX_BOUNCES = 50`.
- `src/main.rs:27-45` - `ray_colour` bounce loop; it reads only `hit.material.scatter`.
- `src/main.rs:52-70` - `scene()` adds the diffuse centre sphere, the diffuse ground and the metal
  sphere at `(0.85, -0.25, -1.3)` with radius `0.25`.
- `src/main.rs:73-86` - `render` creates one `Rng::new(SEED)` and threads it through every pixel.
- `src/main.rs:88-90` - `to_byte` applies gamma 2; unchanged by this phase.
- `src/main.rs:116-125` - `the_top_row_is_sky`; it stays.
- `src/vec3.rs:17-19` - `dot`; `31-37` - `length` and `unit`; `40-80` - `Add`, `Sub`, `Neg`,
  `Mul<f64>`, `Mul<Vec3>` and `Div<f64>`. There is no `length_squared`, so use `v.dot(v)`.
- `src/ray.rs:5-18` - `Ray { pub origin, pub direction }`, `Ray::new`.
- `src/rng.rs:3-22` - `Rng::new(seed)`, `next_f64` in 0..1. For `Rng::new(7)` the first draw is
  `0.8202466665411988`, which the test below relies on.
- `src/camera.rs:13-36` - a pinhole camera with a 4 by 2 viewport at `z = -1`; the glass position
  below is inside the frame.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map currently says
  "`material.rs` (the `Material` trait and the diffuse and metal materials)".
- `docs/requirements.md:15-16` - item 4 already states the glass behaviour this phase implements.

**Read first (do not invent):**
- `src/material.rs` - whole file: the trait, the two existing materials, `reflect`, and the test
  module shape.
- `src/hittable.rs` - whole file: the record's fields and their meaning, especially that `normal` is
  outward.
- `src/sphere.rs` - whole file: how the record is built and how an inside hit is returned.
- `src/main.rs` - imports, `scene`, `ray_colour`, `render`; confirm no other material switch exists.
- `src/vec3.rs`, `src/ray.rs`, `src/rng.rs` - the operators, `Ray::new` and `next_f64` named above.
- `src/camera.rs` - the viewport, to confirm the new sphere is in frame.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/done/A1-diffuse-and-metal-materials.md` - the frozen
  contract this phase builds on.
- `docs/requirements.md` item 4 - the glass behaviour and the no-attenuation clause.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate command.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the new struct,
  constructor, doc comments and test names.
- `my-workflow` skill - load it before editing `AGENT-INSTRUCTIONS/LOCAL/project.md`; edits under
  `AGENT-INSTRUCTIONS/` outside `PLANS/` are held until that skill is loaded.

**Build plan:**
1. `src/material.rs` - add `Dielectric` after the `Metal` impl (after line 59) and before
   `fn reflect`:
   - `/// A glass material that refracts by its refractive index and reflects at total internal reflection.`
     `pub struct Dielectric { pub refractive_index: f64 }`.
   - `impl Dielectric` with `/// Create a glass material with a refractive index.`
     `pub fn new(refractive_index: f64) -> Self { Dielectric { refractive_index } }`.
   - `impl Material for Dielectric` with exactly this `scatter` body:
     ```rust
     fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
         let entering = ray_in.direction.dot(hit.normal) < 0.0;
         let normal = if entering { hit.normal } else { -hit.normal };
         let refraction_ratio = if entering {
             1.0 / self.refractive_index
         } else {
             self.refractive_index
         };
         let unit_direction = ray_in.direction.unit();
         let cos_theta = (-unit_direction).dot(normal).min(1.0);
         let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
         let cannot_refract = refraction_ratio * sin_theta > 1.0;
         let direction = if cannot_refract
             || reflectance(cos_theta, refraction_ratio) > rng.next_f64()
         {
             reflect(unit_direction, normal)
         } else {
             refract(unit_direction, normal, refraction_ratio)
         };
         Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
     }
     ```
   - The entering test is the sign of the incoming direction dot the outward `hit.normal`. Flip a
     local copy of the normal for a leaving ray; do not mutate `hit.normal`, add a field or add a
     second normal source. `refraction_ratio` is the ratio that Snell's law uses for that side.
   - `cannot_refract` is total internal reflection. Otherwise Schlick's approximation chooses
     reflection when its reflectance exceeds one `rng.next_f64()` draw, and refraction when it does
     not. Schlick is evaluated only when total internal reflection does not already decide.
   - Reuse the existing `reflect` unchanged. Add exactly two private helpers below it:
     ```rust
     fn refract(unit_direction: Vec3, normal: Vec3, refraction_ratio: f64) -> Vec3 {
         let cos_theta = (-unit_direction).dot(normal).min(1.0);
         let r_out_perp = (unit_direction + normal * cos_theta) * refraction_ratio;
         let r_out_parallel = normal * -(1.0 - r_out_perp.dot(r_out_perp)).sqrt();
         r_out_perp + r_out_parallel
     }

     fn reflectance(cosine: f64, refraction_ratio: f64) -> f64 {
         let r0 = ((1.0 - refraction_ratio) / (1.0 + refraction_ratio)).powi(2);
         r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
     }
     ```
     `normal` passed to `refract` is the local normal against the ray, so `cos_theta` is positive.
     Do not add a third helper or a second reflection formula.
2. `src/main.rs` - import `Dielectric` in the existing material import:
   `use material::{Dielectric, Lambertian, Metal};`. Add the glass sphere to `scene()` after the
   metal entry, keeping the existing three objects and their order:
   ```rust
   world.add(Box::new(Sphere::new(
       Vec3::new(-0.85, -0.25, -1.3),
       0.25,
       Rc::new(Dielectric::new(1.5)),
   )));
   ```
   The glass sphere rests on the ground at `y = -0.5` and does not intersect the centre sphere
   (centre distance about `0.935`, radii sum `0.75`). No other `main.rs` edit.
3. `src/material.rs` `mod tests` - add the three tests and the small comparison helper named in
   `Tests` below. Do not change the existing diffuse or metal tests.
4. `AGENT-INSTRUCTIONS/LOCAL/project.md` - after loading the `my-workflow` skill, change only the
   repository-map phrase for `material.rs` to
   "`material.rs` (the `Material` trait and the diffuse, metal and glass materials)", keeping the
   rest of the line and file unchanged.
5. `docs/` - no page changes. Item 4 of `docs/requirements.md` already describes refraction,
   total internal reflection and Schlick, and `README.md` still describes the fixed scene. No new
   module is added, so the map update in step 4 is the only documentation edit.

**Callers / wiring to update:**
- `src/main.rs:16` - material import gains `Dielectric`.
- `src/main.rs:52-70` `scene()` - adds one glass `Sphere`; the existing three entries keep their
  values and order.
- `src/material.rs` - `Dielectric` implements the existing `Material` trait; no caller changes.
- `src/hittable.rs`, `src/sphere.rs`, `src/main.rs` `ray_colour`/`render`/`to_byte` - no edit.
- `src/sphere.rs` tests - no edit; they pass an existing material.
- No other `Sphere::new` caller exists (the two sphere tests and `scene()` only).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or CLI option. The refractive index is a
  scene literal in `scene()`.
- Retained records and their named consumer/owner: none. Nothing is logged, stored or hashed; the
  render returns pixels to `write_ppm` and exits.

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - changed: adds `Dielectric`, the private `refract` and `reflectance` helpers, and three tests.
- `src/main.rs` - changed: imports `Dielectric` and adds the glass sphere to `scene()`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: the repository map names the glass material.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only. No `unsafe`. Rendering stays single-threaded.
- All randomness goes through the one `Rng` created in `render`; the only draw in this phase is the
  Schlick comparison. Never call an OS or time source, never re-seed per pixel, never add a second
  generator and do not change `SEED`.
- Do not change `HitRecord`: no `front_face`, no ray-facing normal, no texture fields. The entering
  test is the sign of the incoming direction dot the record's outward normal, and the leaving case
  flips a local copy only. `Sphere` and `HittableList` stay as they are.
- Do not change `src/material.rs`'s existing `Material`, `Lambertian`, `Metal`, `reflect` or
  `random_unit_vector` behaviour, the bounce loop, `sky_colour`, `to_byte`, `write_ppm` or the
  existing test assertions.
- Glass does not attenuate: the returned attenuation is exactly `Colour::new(1.0, 1.0, 1.0)`. Do not
  add a tint, absorption coefficient or albedo field.
- Do not clamp or validate the refractive index, and do not add a near-zero-direction guard or a
  fallback colour.
- No dispersion, nested media, roughness, thin-film interference, new shapes, texture coordinates,
  bounding boxes, sampling or jitter, command line, PNG writer or progress output; later phases or
  plans own those.
- Permanent code comments and docs never mention a plan or phase.
- Never stage or commit `AGENT-INSTRUCTIONS/` paths; commits touch only `src/` files.

**Tests:**
- New in `src/material.rs` `mod tests`, exactly three functions:
  - `glass_reflects_a_ray_hitting_from_inside_at_total_internal_reflection`:
    `Dielectric::new(1.5)`, `HitRecord` with point `(0.0, 0.0, 1.0)`, outward normal
    `(0.0, 0.0, 1.0)` and its own `Rc::new(Dielectric::new(1.5))`; incoming ray from the origin along
    `Vec3::new(1.0, 0.0, 1.0).unit()`; `Rng::new(7)`. Assert the attenuation is
    `Colour::new(1.0, 1.0, 1.0)` and the scattered direction is
    `Vec3::new(1.0, 0.0, -1.0).unit()` within `1e-9`. This direction is the total internal
    reflection because `1.5 * sin(45 degrees) > 1`.
  - `glass_bends_a_ray_entering_at_an_angle`: `Dielectric::new(1.5)`, `HitRecord` with point
    `(0.0, 0.0, 1.0)`, outward normal `(0.0, 0.0, 1.0)` and its own `Rc::new(Dielectric::new(1.5))`;
    incoming ray from the origin along `Vec3::new(1.0, 0.0, -1.0).unit()`; `Rng::new(7)`. Assert the
    attenuation is `Colour::new(1.0, 1.0, 1.0)` and the scattered direction is
    `Vec3::new(0.4714045207910317, 0.0, -0.8819171036881969)` within `1e-9`. With seed 7 the first
    draw is `0.8202466665411988`, above the Schlick reflectance of about `0.042`, so the refraction
    branch is taken deterministically.
  - `glass_reflects_at_a_grazing_angle`: the same material, record and seed, with incoming direction
    `Vec3::new(1.0, 0.0, -0.02).unit()`. Assert the attenuation is `Colour::new(1.0, 1.0, 1.0)` and
    the scattered direction is `Vec3::new(1.0, 0.0, 0.02).unit()` within `1e-9`. At this angle the
    ray is not totally internally reflected, and Schlick's reflectance of about `0.908` exceeds the
    first draw `0.8202466665411988`, so the reflection branch is taken.
  - Add one private test helper, not a test function:
    `fn assert_close(actual: Vec3, expected: Vec3)` asserting each component differs by less than
    `1e-9`, with the two vectors in the failure message.
- Kept unchanged: the three A1 material tests, the two `src/sphere.rs` tests and
  `src/main.rs` `the_top_row_is_sky`.
- Budget: 3 new test functions (the REPO-RULES §3a cap, not a quota), 0 deleted, no existing test
  adapted. No other test is added.
- Fast gate: `~/.cargo/bin/cargo test material`, `~/.cargo/bin/cargo test`, then
  `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`,
  `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image - required, because a material and the scene changed; agent
  generation - not affected, not run.
- Slow gate (>2 minutes): none; the 200 by 100 render finishes in seconds.

**Acceptance test:**
- **Executor:** agent, all steps from this worktree with the available tools.
- Rendered image and reproducibility:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a2.ppm` and again
     `~/.cargo/bin/cargo run --release > /tmp/opencode/a2-repeat.ppm`; `cmp /tmp/opencode/a2.ppm
     /tmp/opencode/a2-repeat.ppm` must print nothing (same bytes, requirement 6).
  2. Convert for viewing with the throwaway P3-to-PNG script in `/tmp/opencode` used for A1. If it is
     missing, write the same throwaway script there; it is never committed or added to the
     repository. Run `python3 /tmp/opencode/ppm2png.py /tmp/opencode/a2.ppm /tmp/opencode/a2.png`
     and open `/tmp/opencode/a2.png` with the file-read image viewer.
  3. Expected picture: the sky gradient, grey ground, matte red-brown centre sphere and grey metal
     sphere on the right are as before, and a glass sphere of the same size sits on the ground on the
     left. The glass shows the sky and ground through it, with a bright edge where rays reflect
     internally. Some single-sample diffuse noise and occasional black pixels at the 50-bounce limit
     remain around the scene; the glass shape is still identifiable and there is no normal-gradient
     colouring or pure-white blowout across the whole image.
  4. If the viewer is unavailable, say so and report the failure instead of claiming the image looks
     right; do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/material.rs` contains `Dielectric` with `refractive_index`, the `refract` and
      `reflectance` helpers, and no attenuation or tint.
- [ ] Glass tells entering from leaving by the incoming direction dot the record's outward normal,
      flips only a local normal, and adds no face flag or `HitRecord` field.
- [ ] `scene()` adds exactly one glass sphere and keeps the three existing entries and their values;
      the glass sphere rests on the ground and does not intersect the centre sphere.
- [ ] `Cargo.toml` still has no dependency, `src/` has no `unsafe`, and all randomness comes from the
      single `Rng` seeded with `SEED`.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass; two renders are
      byte-identical.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added and 0 deleted.
- [ ] `docs/requirements.md` item 4 and `README.md` are still accurate; the repository map in
      `AGENT-INSTRUCTIONS/LOCAL/project.md` names the glass material; no page or comment refers to a
      plan.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision plus tested head SHA, command
      results, omitted conditional gates with reasons, test-budget line); acceptance evidence is the
      two-step render check above.
- [ ] On passing evidence: compress this file into `phases/done/A2-glass.md` (frozen contract only)
      and flip the `full-plan.md` A2 row to `done`; then continue review and advance.

**Carry-over (release):** plan-b's face-side change turns `HitRecord.normal` ray-facing and adds
`front_face`. The release reconciles this phase's entering test with that record: an outside hit
keeps the same result, and an inside hit uses `front_face` instead of the sign of the direction dot
the outward normal. This phase adds neither the flag nor the ray-facing normal.

**Exit:** every object still has a material, the scene contains a glass sphere that refracts and
internally reflects its background, the same seed renders identical bytes, the named tests and fast
gate pass, and the rendered image shows the matte, metal and glass spheres together.
