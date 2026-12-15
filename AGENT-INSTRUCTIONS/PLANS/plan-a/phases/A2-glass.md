## Phase A2 - Glass

**Status:** active.
**Depends on:** A1 (done contract in `phases/done/A1-diffuse-and-metal-materials.md`).
**Scope:** add a `Dielectric` glass material to `src/material.rs` (Snell refraction, total internal
reflection, Schlick choice, no attenuation), and add one glass sphere to the scene in `src/main.rs`.
Nothing else changes: the bounce loop, hit record, sphere, camera and output stay as A1 left them.
**Gate level:** standard - bounded runtime behaviour in one material and one scene entry; targeted
material tests plus the fast gate and the rendered-image conditional gate are enough.
**Simplicity statement:** this phase handles glass only through the one `Material` scatter path A1
built. It does not add a face-side flag, does not change what `HitRecord.normal` holds, does not
handle dispersion, tinted glass, hollow spheres or sampled pixels, and adds no validation of the
refractive index, no clamp and no fallback colour. The entering/leaving decision comes from the
outward normal already on the record and the ray direction, computed inside `scatter`.

**Current state (verified):**
- `src/material.rs:8-11` - `pub trait Material { fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>; }`.
- `src/material.rs:13-53` - `Lambertian` and `Metal`, each with `pub fn new(...) -> Self` storing public fields.
- `src/material.rs:55-57` - private `fn reflect(v: Vec3, n: Vec3) -> Vec3 { v - n * (2.0 * v.dot(n)) }`, the helper the reflection branch reuses.
- `src/material.rs:59-71` - private `fn random_unit_vector(rng: &mut Rng) -> Vec3`. Glass draws randomness only for the Schlick choice, via `rng.next_f64()`.
- `src/material.rs:73-138` - tests module with the three A1 material tests; new tests go beside them.
- `src/hittable.rs:11-16` - `HitRecord { t, point, normal, material }`; `normal` is the **outward** normal (see `src/sphere.rs:48`, `(point - self.center) / self.radius`). There is no front-face field.
- `src/main.rs:16` - `use material::{Lambertian, Metal};`. `src/main.rs:51-69` - `scene()` adds centre diffuse, ground diffuse, then metal at `Vec3::new(0.85, -0.25, -1.3)`, radius `0.25`.
- `src/main.rs:33` - the loop calls `hit.material.scatter(&ray, &hit, rng)` and multiplies the returned attenuation, so a white attenuation leaves colour unchanged.
- `src/rng.rs:20-22` - `next_f64` returns a value in 0..1. `src/vec3.rs` - `dot`, `unit`, `length`, `Neg`, `Add`, `Sub`, `Mul<f64>`, `Div<f64>` exist; there is no `length_squared`, so write `p.dot(p)` where a squared length is needed. There is no `f64 * Vec3`; write the scalar first in `Vec3 * f64` order.
- `docs/requirements.md` item 4 - glass refracts by its refractive index using Snell's law, reflects on total internal reflection, chooses by Schlick's approximation otherwise, and does not attenuate.

**Read first (do not invent):**
- `src/material.rs` - the trait, both existing materials, `reflect`, and the test style (seeded `Rng::new(7)`, hand-built `HitRecord` with `Rc::new(...)` material, component-wise asserts within `1e-9`).
- `src/hittable.rs` and `src/sphere.rs:44-50` - `normal` is outward on every record this phase receives; a ray leaving the sphere has a positive dot with it.
- `src/vec3.rs` - operators and `unit()` listed above; `ray.rs` - `Ray::new(origin, direction)` and `Ray.at`.
- `docs/requirements.md` item 4 and `AGENT-INSTRUCTIONS/LOCAL/gates.md` - behaviour and gate commands.

**Build plan:**
1. `src/material.rs` - add the glass material after `Metal` and before the helpers, reusing `reflect`:
   - Doc comment: `/// A glass material that refracts by its refractive index and does not attenuate.`
   - `pub struct Dielectric { pub refraction_index: f64 }` with `pub fn new(refraction_index: f64) -> Self { Dielectric { refraction_index } }`. Do not validate or clamp the index.
   - `impl Material for Dielectric`, `fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>`:
     ```rust
     let unit_direction = ray_in.direction.unit();
     let front_face = unit_direction.dot(hit.normal) < 0.0;
     let normal = if front_face { hit.normal } else { -hit.normal };
     let ratio = if front_face { 1.0 / self.refraction_index } else { self.refraction_index };
     let cos_theta = (-unit_direction).dot(normal).min(1.0);
     let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
     let scattered = if ratio * sin_theta > 1.0 || schlick(cos_theta, ratio) > rng.next_f64() {
         reflect(unit_direction, normal)
     } else {
         refract(unit_direction, normal, ratio)
     };
     Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, scattered)))
     ```
     Notes: `hit.normal` is outward, so a leaving ray dots positive with it and `front_face` is false; `normal` is then the outward normal turned against the ray, which is the normal refraction and reflection formulas need. `rng.next_f64()` is drawn only on the Schlick branch because `||` short-circuits after the total-internal-reflection test. Always return `Some` with white attenuation.
   - Private helpers beside `reflect`, exactly these two and no others:
     ```rust
     fn refract(v: Vec3, n: Vec3, eta: f64) -> Vec3 {
         let cos_theta = (-v).dot(n);
         let r_out_perp = (v + n * cos_theta) * eta;
         let r_out_parallel = n * (-(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt());
         r_out_perp + r_out_parallel
     }

     fn schlick(cos_theta: f64, ratio: f64) -> f64 {
         let r0 = (1.0 - ratio) / (1.0 + ratio);
         let r0 = r0 * r0;
         r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
     }
     ```
     `v` is a unit vector at both call sites (`unit_direction`); do not renormalise inside the helpers.
2. `src/main.rs` - scene and import only:
   - `use material::{Dielectric, Lambertian, Metal};` (replaces line 16).
   - In `scene()`, after the metal sphere, add the glass sphere:
     `world.add(Box::new(Sphere::new(Vec3::new(-1.0, 0.0, -1.0), 0.5, Rc::new(Dielectric::new(1.5)))));`
     Radius `0.5` rests its bottom on the ground surface (`y = -0.5`) like the centre sphere, and its nearest point to the centre sphere is the single tangent point at `x = -0.5`; the spheres do not overlap. Keep the existing add order and add glass last.
   - No other edit to `src/main.rs`: `ray_colour`, `render`, `to_byte` and the sky test stay untouched.
3. `AGENT-INSTRUCTIONS/LOCAL/project.md` - repository map: extend the `material.rs` entry from
   `material.rs` (the `Material` trait and the diffuse and metal materials) to name glass too:
   `material.rs` (the `Material` trait and the diffuse, metal and glass materials). Load the
   `agent-instructions` skill before editing under `AGENT-INSTRUCTIONS/` outside `PLANS/`.
4. Tests and docs - see the Tests section. No `docs/` page changes: `docs/requirements.md` item 4
   already states this behaviour and `README.md` stays accurate.

**Callers / wiring to update:**
- `src/main.rs:51` `scene()` - one sphere added with a `Dielectric` material; the only construction site.
- `src/main.rs:33` - calls `scatter` through the trait object; it needs no edit and no import of `Material` in `main.rs`.
- No other caller of `Material`, `Sphere::new` or `HitRecord` exists (grep `src/` before editing).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or CLI option. The refractive index `1.5` is a scene literal in `scene()`.
- Retained records and their named consumer/owner: none. Nothing is logged, stored or hashed.

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - changed: `Dielectric` material with `refract` and `schlick` helpers, reusing `reflect`; three new tests in its tests module
- `src/main.rs` - changed: import `Dielectric`; scene gains a glass sphere at `(-1.0, 0.0, -1.0)` with index `1.5`
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: repository map names glass in the `material.rs` entry
- Adds: nothing (no dependency, config key, migration or generated file)
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only. Single-threaded, no `unsafe`, all randomness through the one seeded `Rng` in `render`.
- Do not add a `front_face` field or any other field to `HitRecord`, and do not change what `HitRecord.normal` holds. Entering versus leaving is decided inside `scatter` from the outward normal and the ray direction.
- Do not clamp or validate `refraction_index` or `cos_theta` beyond the `.min(1.0)` written above; the `.abs()` inside `refract` guards only the square root against rounding.
- Do not attenuate glass, do not special-case glass in `main.rs`, and do not add a second scatter path. The loop's existing multiplication by a white attenuation is the whole integration.
- Do not touch `Lambertian`, `Metal`, `random_unit_vector`, the camera, sampling, `to_byte` or the sky test.
- Permanent code comments and docs never mention a plan or phase.

**Tests:**
- New (3 functions, the REPO-RULES §3a cap) in `src/material.rs` `mod tests`, each seeding one `Rng::new(7)` and building its `HitRecord` in the A1 style with `Rc::new(Dielectric::new(1.5))`:
  - `glass_refracts_a_ray_entering_at_45_degrees_toward_the_normal`: `hit.normal = Vec3::new(0.0, 0.0, 1.0)`, `hit.point = Vec3::new(0.0, 0.0, -1.0)`, incoming direction `Vec3::new(0.7071067811865476, 0.0, -0.7071067811865476)`. Schlick at 45 degrees is about `0.042` and the first draw from seed 7 is about `0.820`, so the ray refracts. Assert attenuation is `Colour::new(1.0, 1.0, 1.0)`, origin is the hit point, and direction is within `1e-9` per component of `Vec3::new(0.4714045207910317, 0.0, -0.8819171036881969)` (`2/3 * sqrt(2)/2` across, `-sqrt(7)/3` along).
  - `glass_reflects_inside_at_more_than_the_critical_angle`: `hit.normal = Vec3::new(0.0, 0.0, 1.0)` (outward), incoming direction `Vec3::new(0.8, 0.0, 0.6)` from inside, so the ratio times the sine of the angle is `1.5 * 0.8 = 1.2 > 1` and total internal reflection applies whatever the draw. Assert attenuation is white and direction is within `1e-9` of `Vec3::new(0.8, 0.0, -0.6)`.
  - `glass_passes_a_head_on_ray_straight_through`: `hit.normal = Vec3::new(0.0, 0.0, 1.0)`, incoming direction `Vec3::new(0.0, 0.0, -1.0)`. Assert attenuation is white, `x` and `y` of the direction are within `1e-9` of `0.0`, and `z` is within `1e-9` of `-1.0`.
- Changed/deleted: none. The three A1 material tests and both `src/sphere.rs` tests stay as they are.
- Fast gate: `~/.cargo/bin/cargo test material`, `~/.cargo/bin/cargo test`, then `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image - required, because a scene object and its material changed; agent generation - not affected, not run.
- Slow gate (>2 minutes): none; the release render finishes in seconds.

**Acceptance test:**
- **Executor:** agent.
- Rendered image:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a2.ppm`, convert to PNG with the throwaway stdlib script at `/tmp/opencode/ppm2png.py` built for A1 (never committed), and open `/tmp/opencode/a2.png` with the file-read image viewer. If that script or viewer is unavailable, say so and report the failure instead of claiming the image looks right.
  2. Expected picture: the matte centre sphere, the metal sphere and the ground as in A1, plus a clear glass sphere on the left resting on the ground. Through the glass sphere the background appears bent and inverted (the ground and sky swapped behind it), with a bright rim where the surface grazes the view. No black sphere, no normal-gradient colours inside the glass.
  3. Run the render twice and require `cmp` of the two PPM files to print nothing: the Schlick choice draws from the seeded generator, so the bytes stay reproducible.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Dielectric` exists in `src/material.rs` with only `refract` and `schlick` added beside `reflect`; entering/leaving comes from the outward normal and the ray direction inside `scatter`.
- [ ] Glass returns white attenuation on every path and never returns `None`; total internal reflection and the Schlick choice select reflection, Snell refraction selects the refracted direction.
- [ ] The scene's glass sphere rests on the ground and does not overlap the centre sphere.
- [ ] `Cargo.toml` still has no dependency and `src/` has no `unsafe`; all randomness comes from the single seeded `Rng`.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass, with two renders byte-identical.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 added tests and none deleted.
- [ ] `docs/requirements.md` and `README.md` stay accurate with no wording change; the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names glass under `material.rs`; no page or comment refers to a plan.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision plus tested head SHA, command results, omitted conditional gates with reasons, test-budget line).
- [ ] On passing evidence: compress this file into `phases/done/A2-glass.md` (frozen contract only) and flip the `full-plan.md` A2 row to `done`.

**Exit:** a glass sphere sits in the scene and refracts, totally internally reflects and Schlick-reflects rays by its refractive index with no attenuation, while every A1 behaviour and gate stays green.
