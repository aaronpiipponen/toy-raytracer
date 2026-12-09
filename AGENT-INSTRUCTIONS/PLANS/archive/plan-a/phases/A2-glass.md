## Phase A2 - Glass

**Status:** active.
**Depends on:** A1r (done) and the settled contract with the geometry plan, `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A1+plan-b-B2.md`.
**Scope:** add a `Dielectric` glass material to `src/material.rs` with Snell refraction, total internal reflection and Schlick's approximation; give `HitRecord` the outward normal on this branch so glass can tell entering from leaving with the ray direction, and fill that field in `HitRecord::new`; add one glass sphere to the scene in `src/main.rs`; adapt the existing material test literals and add focused glass tests; update the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md`. No face flag, texture coordinates, new shape, sampling, absorption, dispersion or command line is added.
**Gate level:** standard - bounded runtime behaviour (an image renderer) with pure material math and no durable state, config, security or data-access seam; targeted material tests plus the fast gate and the rendered-image conditional gate are enough.
**Simplicity statement:** this phase handles one more material: homogeneous glass with a constant refraction index in air. It does not handle dispersion, coloured absorption, roughness, nested dielectrics, a refraction index of zero or negative, or a refractive boundary at the ground. The scene uses 1.5 and the code validates nothing. The branch adds one outward-normal field to the record only to derive the face side, and the release replaces that derivation with the record's `front_face`. No second refraction path, reflection clamp or fallback colour is added.

**Current state (verified):**
- `src/material.rs:8-12` - `pub trait Material` with `fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>`; the return is the attenuation and the scattered ray.
- `src/material.rs:14-54` - `Lambertian` and `Metal`; `Metal` uses the private `reflect` helper at `src/material.rs:56-58` and the private `random_unit_vector` at `src/material.rs:60-72`. There is no glass type.
- `src/material.rs:74-135` - the tests module builds three `HitRecord` literals with fields `t`, `point`, `normal` and `material`; one test reaches the absorbed metal branch through a normal that points along the ray.
- `src/hittable.rs:11-16` - `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub material: Rc<dyn Material> }`; there is no outward normal and no face flag.
- `src/hittable.rs:18-39` - `HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, material: Rc<dyn Material>) -> Self` turns `normal` against the ray with `ray.direction.dot(outward_normal) < 0.0` and stores the material. `outward_normal` is discarded after that.
- `src/hittable.rs:58-69` - `HittableList::hit` reads its running limit with `nearest.as_ref().map_or(t_max, |hit| hit.t)`; the record is not `Copy`.
- `src/sphere.rs:10-24` - `Sphere { pub center, pub radius, pub material: Rc<dyn Material> }` and `Sphere::new(center, radius, material)`; `src/sphere.rs:27-53` passes `outward_normal` to `HitRecord::new`. These files need no change this phase.
- `src/main.rs:16` - `use material::{Lambertian, Metal};`; `src/main.rs:22-25` - `WIDTH`, `HEIGHT`, `SEED = 7`, `MAX_BOUNCES = 50`.
- `src/main.rs:29-45` - `ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour` follows the scattered ray for `MAX_BOUNCES`, returns the running colour times the sky gradient on a miss, and returns black when a material absorbs or the limit is reached.
- `src/main.rs:53-71` - `scene()` adds the centre diffuse sphere, the ground diffuse sphere and the metal sphere at `(0.85, -0.25, -1.3)`, radius 0.25, fuzz 0.3. There is no glass sphere.
- `src/main.rs:77` - `render` creates one `Rng::new(SEED)`; `src/main.rs:89-91` - `to_byte` applies gamma 2 by square root.
- `src/vec3.rs` - `Vec3::new`, `dot`, `unit`, `length`; operators `Add`, `Sub`, `Neg`, `Mul<f64>`, `Mul<Vec3>`, `Div<f64>`; `pub type Colour = Vec3`; there is no `f64 * Vec3`, so write the scalar first inside `Vec3 * f64` order.
- `src/ray.rs:11-18` - `Ray::new(origin, direction)` and `Ray::at(t)`.
- `src/rng.rs:7-22` - `Rng::new(seed: u64)`, `next_u64` and `next_f64` (a float in 0..1). Seed 7's first `next_f64` value is 0.8202 (rounded); the phase tests below rely on that value.
- `Cargo.toml` - `[dependencies]` is empty.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A1+plan-b-B2.md` - the branch and release record contract. This branch has no face flag, and the release record has `front_face` and no outward normal; A2 owns the small release adaptation. Authoritative, do not reopen.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/done/A1r-diffuse-and-metal-materials.md` - the frozen A1r contract this phase builds on.
- `docs/requirements.md` items 1 to 6 - item 4 is the glass behaviour: refraction by the index with Snell's law, reflection on total internal reflection, a Schlick choice otherwise, and no attenuation.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - no dependency, reproducible randomness from `src/rng.rs` under a fixed seed, single-threaded, no `unsafe`, one concept per module, materials shared as `Rc<dyn Material>`.
- `src/material.rs`, `src/hittable.rs`, `src/main.rs`, `src/sphere.rs`, `src/vec3.rs`, `src/ray.rs`, `src/rng.rs` - the signatures above; use them exactly.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image conditional gate.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the new doc comments and test names.

**Build plan:**
1. `src/hittable.rs`, `HitRecord` - add the outward normal on this branch:
   - the struct gains `pub outward_normal: Vec3` between `normal` and `material`, and the doc comment becomes two lines:
     ```rust
     /// Where a ray hit a surface: the distance along the ray, the point, the normal
     /// facing against the ray, the outward normal, and the material of the object that was hit.
     ```
   - in `HitRecord::new`, add `outward_normal,` to the struct literal beside `normal,`; the signature stays `(ray, t, point, outward_normal, material)` and the normal is still turned against the ray as it is now. No other change to the file.
2. `src/material.rs`, add the glass material after `Metal` and before the private helpers:
   - ```rust
     /// A glass material: refracts by its refraction index, reflects on total internal
     /// reflection, and chooses between reflection and refraction by Schlick's approximation.
     /// It does not attenuate.
     pub struct Dielectric {
         pub refraction_index: f64,
     }

     impl Dielectric {
         pub fn new(refraction_index: f64) -> Self {
             Dielectric { refraction_index }
         }
     }

     impl Material for Dielectric {
         fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
             let front_face = ray_in.direction.dot(hit.outward_normal) < 0.0;
             let refraction_ratio = if front_face {
                 1.0 / self.refraction_index
             } else {
                 self.refraction_index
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
   - add the two private helpers after `reflect`, before `random_unit_vector`:
     ```rust
     fn refract(v: Vec3, n: Vec3, eta_ratio: f64) -> Vec3 {
         let cos_theta = (-v).dot(n).min(1.0);
         let r_out_perp = (v + n * cos_theta) * eta_ratio;
         let r_out_parallel = n * -(1.0 - r_out_perp.dot(r_out_perp)).sqrt();
         r_out_perp + r_out_parallel
     }

     fn schlick(cosine: f64, refraction_ratio: f64) -> f64 {
         let mut r0 = (1.0 - refraction_ratio) / (1.0 + refraction_ratio);
         r0 *= r0;
         r0 + (1.0 - r0) * (1.0 - cosine).powi(3)
     }
     ```
   - the front-face flag is computed only to choose the refraction ratio. The refraction and reflection math uses `hit.normal`, which already faces against the ray. The TIR test precedes the Schlick comparison so a TIR ray does not consume a random value. Glass always returns `Some` with attenuation `Colour::new(1.0, 1.0, 1.0)`.
3. `src/main.rs` - wire the material and the scene:
   - the import becomes `use material::{Dielectric, Lambertian, Metal};`.
   - in `scene()`, after the metal sphere, add exactly:
     ```rust
     world.add(Box::new(Sphere::new(
         Vec3::new(-0.85, -0.25, -1.3),
         0.25,
         Rc::new(Dielectric::new(1.5)),
     )));
     ```
     The glass sphere has its bottom at y = -0.5 and clears the centre sphere (centre distance about 0.94, radii sum 0.75).
   - no other change to `ray_colour`, `render`, `to_byte` or `write_ppm`.
4. `src/material.rs`, tests - adapt the three existing literals and add the three glass tests below. Each existing literal gains `outward_normal: Vec3::new(0.0, 0.0, 1.0)` for the two normal `(0, 0, 1)` records and `outward_normal: Vec3::new(0.0, 0.0, -1.0)` for the absorbed-metal record. No other test assertion changes.
5. `AGENT-INSTRUCTIONS/LOCAL/project.md` - load the `my-workflow` skill first, because edits under `AGENT-INSTRUCTIONS/` outside `PLANS/` are held otherwise. Change the map entry for `material.rs` from "(the `Material` trait and the diffuse and metal materials)" to "(the `Material` trait and the diffuse, metal and glass materials)". Keep every other entry and the rest of the file unchanged; the file is shared across worktrees.

**Callers / wiring to update:**
- `src/hittable.rs:11-16` - the record gains `outward_normal`; `src/hittable.rs:32-37` - the constructor literal fills it.
- `src/material.rs:74-135` - the three existing test literals gain `outward_normal`; the new `Dielectric` is consumed by `impl Material` and the new tests.
- `src/main.rs:16` - the import gains `Dielectric`; `src/main.rs:53-71` `scene()` adds the glass sphere.
- `src/sphere.rs` - no change: it already passes the outward normal to `HitRecord::new`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - repository map entry for `material.rs`.
- No other caller of `HitRecord`, `HitRecord::new`, `Material`, `Sphere::new` or `ray_colour` exists.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or CLI option. The refraction index and the glass position stay literals in `scene()` and the material constructor.
- Retained records and their named consumer/owner: none. Nothing is logged, stored or hashed; the render returns pixels to `write_ppm` and exits.

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - changed: adds `Dielectric`, `refract`, `schlick` and three glass tests, and adapts the existing test literals.
- `src/hittable.rs` - changed: `HitRecord` gains the branch-only outward normal and stores it in the constructor.
- `src/main.rs` - changed: imports `Dielectric` and adds the glass sphere to the scene.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: the repository map names the glass material.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only.
- All randomness goes through the one `Rng` in `render` via `next_f64`; never call an OS or time source, never re-seed, never add a second generator; keep `SEED = 7`.
- Single-threaded, no `unsafe`.
- The record still has no `front_face`, no `u` and no `v` on this branch. The only record change is the `outward_normal` field and its assignment. Do not change the five-argument `HitRecord::new` signature to a union form.
- Glass does not attenuate: return `Colour::new(1.0, 1.0, 1.0)` with the scattered ray, never `None`.
- Use `hit.normal` (the ray-facing normal) for refraction, reflection and the cosine. Use `hit.outward_normal` and the ray direction only to compute the face side and the refraction ratio on this branch.
- Check total internal reflection before the Schlick comparison, exactly as the code above does, so a TIR ray consumes no random value.
- Reuse the private `reflect` helper; do not write a second reflection expression. Do not clamp `refraction_index`, the cosine or the refracted vector.
- Do not change `Lambertian`, `Metal`, the bounce loop, gamma, sampling, the sky gradient, the PNG/PPM output, the command line or the two other spheres.
- Do not modify `src/vec3.rs`, `src/camera.rs`, `src/ray.rs`, `src/rng.rs`, `src/sphere.rs`, `docs/`, `README.md` or `Cargo.toml`.
- Permanent code comments and docs never mention a plan or phase.
- Release adaptation, recorded here for the release merge: the release record drops `outward_normal` and carries `front_face`. `Dielectric` then replaces `ray_in.direction.dot(hit.outward_normal) < 0.0` with `hit.front_face` and keeps `hit.normal` for every other expression. Do not build that union form on this branch.

**Tests:**
- New (3 functions, the phase maximum):
  - `src/material.rs` `a_glass_ray_entering_at_an_angle_refracts_by_snell` - `let theta = 30.0_f64.to_radians();` and a `HitRecord` literal with `t: 1.0`, `point: Vec3::new(0.0, 0.0, 0.0)`, `normal: Vec3::new(0.0, 0.0, 1.0)`, `outward_normal: Vec3::new(0.0, 0.0, 1.0)`, `material: Rc::new(Dielectric::new(1.5))`; incoming ray `Ray::new(Vec3::new(0.0, 0.0, 1.0), Vec3::new(theta.sin(), 0.0, -theta.cos()))` and `Rng::new(7)`. Assert `scatter` returns `Some`, the attenuation equals `Colour::new(1.0, 1.0, 1.0)`, and the direction equals `(1.0 / 3.0, 0.0, -(8.0_f64 / 9.0).sqrt())` component-wise within `1e-9`. Seed 7's first draw (0.8202) is above the Schlick reflectance at this angle (about 0.042), so the refraction branch is chosen.
  - `src/material.rs` `a_glass_ray_leaving_past_the_critical_angle_reflects_internally` - `let z = (1.0 - 0.81_f64).sqrt();` and a `HitRecord` literal with `t: 1.0`, `point: Vec3::new(0.0, 0.0, 0.0)`, `normal: Vec3::new(0.0, 0.0, -1.0)`, `outward_normal: Vec3::new(0.0, 0.0, 1.0)`, `material: Rc::new(Dielectric::new(1.5))`; incoming ray `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.9, 0.0, z))` leaves the surface, and `Rng::new(7)` is used. Assert `scatter` returns `Some`, the attenuation equals `(1.0, 1.0, 1.0)`, and the direction equals `(0.9, 0.0, -z)` within `1e-9`. The refraction ratio times the sine is 1.35, so the total internal reflection branch is chosen before any random value.
  - `src/material.rs` `a_glass_ray_at_grazing_incidence_reflects_by_schlick` - `let theta = 88.0_f64.to_radians();` and a `HitRecord` literal with `t: 1.0`, `point: Vec3::new(0.0, 0.0, 0.0)`, `normal: Vec3::new(0.0, 0.0, 1.0)`, `outward_normal: Vec3::new(0.0, 0.0, 1.0)`, `material: Rc::new(Dielectric::new(1.5))`; incoming ray `Ray::new(Vec3::new(0.0, 0.0, 1.0), Vec3::new(theta.sin(), 0.0, -theta.cos()))` enters at a grazing angle, and `Rng::new(7)` is used. Assert `scatter` returns `Some`, the attenuation equals `(1.0, 1.0, 1.0)`, and the direction equals `(theta.sin(), 0.0, theta.cos())` within `1e-9`. The Schlick reflectance is about 0.903, above seed 7's first draw (0.8202), so the reflection branch is chosen.
  - Each test builds its own `HitRecord` literal, which stays inside the material test exception. The test module already imports `super::*` and `std::rc::Rc`; no new import.
- Adapted: `src/material.rs` - the three existing test literals gain `outward_normal`; their assertions and names stay.
- Kept unchanged: `src/main.rs` `the_top_row_is_sky` (the glass sphere lies below the top row); `src/sphere.rs` both tests; `src/rng.rs` test.
- Budget: 3 new test functions (the §3a cap; not a quota), 0 deleted; no other test is added.
- Fast gate: `~/.cargo/bin/cargo test material`, `~/.cargo/bin/cargo test`, then
  `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`,
  `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image - required, because a material and the scene changed; agent generation - not affected, not run.
- Slow gate (>2 minutes): none; the render of 200x100 pixels finishes in seconds.

**Acceptance test:**
- **Executor:** agent (all steps run from this worktree with the available tools).
- Rendered image and reproducibility:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a2.ppm` and again
     `~/.cargo/bin/cargo run --release > /tmp/opencode/a2-repeat.ppm`; `cmp /tmp/opencode/a2.ppm /tmp/opencode/a2-repeat.ppm`
     must print nothing (same bytes, requirement 6).
  2. Convert for viewing with a throwaway stdlib script in `/tmp/opencode` (never committed or added to the repository). Reuse the `P3` to PNG converter from the A1r acceptance run, or write an equivalent one, and run it on `/tmp/opencode/a2.ppm` to produce `/tmp/opencode/a2.png`; open that file with the image reader.
  3. Expected picture: the same sky and matte ground as before, the red-brown matte centre sphere, and the grey metal sphere on the right. On the left, at the mirror position, a glass sphere: the sky and ground show through it shifted and inverted by refraction, with a bright rim, and the metal and centre spheres are visible distorted near its edges. No flat opaque colour fills the glass sphere, no normal-gradient colours, and no unexplained black regions. Isolated dark pixels at the glass edge and where a total internal reflection sends a ray into the sky are correct behaviour.
  4. Remove the scratch files created in `/tmp/opencode` (`a2.ppm`, `a2-repeat.ppm`, `a2.png`, and the converter script if this run created it).
- If step 2's viewer is unavailable, say so and report the failure instead of claiming the image looks right; do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/material.rs` holds `Dielectric` with Snell refraction, total internal reflection and a Schlick choice, and glass always returns attenuation `(1, 1, 1)`.
- [ ] `HitRecord` carries `outward_normal` on this branch, `HitRecord::new` fills it, and the record still has no `front_face`, `u` or `v`.
- [ ] The scene contains exactly one glass sphere at `(-0.85, -0.25, -1.3)`, radius 0.25, refraction index 1.5, and the other three objects and their materials are unchanged.
- [ ] All randomness still comes from the single `Rng` seeded with `SEED`, and a TIR ray consumes no random value.
- [ ] `Cargo.toml` still has no dependency and `src/` has no `unsafe`.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 added and 0 deleted test functions.
- [ ] `docs/requirements.md` and `README.md` are still accurate, and the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names the glass material; no page or comment refers to a plan.
- [ ] Scratch files from the acceptance run are removed.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision plus tested head SHA, command results, omitted conditional gates with reasons, test-budget line); acceptance evidence is the two-step render check above.
- [ ] On passing evidence: compress this file into `phases/done/A2-glass.md` (frozen contract only) and flip the `full-plan.md` row to `done`.

**Exit:** the rendered image shows a glass sphere that refracts the scene around it, plus the matte centre sphere, matte ground and metal sphere; every object still scatters by its material with the same seeded generator, and the same options render identical bytes.
