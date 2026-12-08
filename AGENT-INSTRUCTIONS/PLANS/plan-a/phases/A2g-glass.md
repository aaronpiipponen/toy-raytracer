## Phase A2g - Glass and the shared hit record (pair resolution)

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`) for the material and render
seams, the shared record design `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-Z1.md` for the
converged record and glass contract, and the branch state at `d096b3f`, which carries A2r's
`render(width, height, samples)` loop.
**Scope:** converge plan-a's `src/hittable.rs`, `src/sphere.rs` and `scene()` to the shared target
record and shape, which carries plan-b B1's face side, ray-facing normal and texture coordinates. Add
the `Dielectric` glass material and one glass sphere to the scene. Adapt A1's material tests to the
record constructor and to a reachable metal-absorption case. The plane and triangle modules and their
scene entries belong to the release resolution, not this phase. The render loop, output, command
line and PNG writer are outside this phase.
**Gate level:** standard - the phase changes runtime behavior, the hit record contract and the
rendered image, with no durable state, external boundary or trust decision. The rendered-image
conditional gate covers the changed material and scene.
**Simplicity statement:** there is no medium interface, no attenuation tint, no roughness, no
dispersion, no Fresnel energy split, no refractive-index validation or clamp, and no second record
constructor. `Dielectric` reads the face side and the ray-facing normal the record already carries.
Unsupported values, such as a zero or negative refractive index, are outside the contract and receive
no handling here.

**Current state (verified):**
- `src/hittable.rs:9-16` - `HitRecord { t, point, normal, material }`, with an outward `normal` and
  no constructor.
- `src/hittable.rs:18-45` - the `Hittable` trait and `HittableList::hit`, which reads the nearest
  distance through `nearest.as_ref().map_or(t_max, |hit| hit.t)`.
- `src/sphere.rs:10-24` - `Sphere { center, radius, material }` and
  `Sphere::new(center, radius, material)`.
- `src/sphere.rs:26-52` - `Sphere::hit` builds a `HitRecord` literal and stores
  `(point - self.center) / self.radius` as the `normal`.
- `src/sphere.rs:54-85` - two tests, `a_ray_through_the_center_hits_the_near_surface` and
  `a_ray_beside_the_sphere_misses`.
- `src/material.rs:9-12` - the `Material` trait with
  `scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>`.
- `src/material.rs:15-31` - `Lambertian` and its `new`.
- `src/material.rs:34-56` - `Metal` and its `new`.
- `src/material.rs:58-61` - `fn reflect(v: Vec3, n: Vec3) -> Vec3`.
- `src/material.rs:63-76` - `fn random_unit_vector(rng: &mut Rng) -> Vec3`.
- `src/material.rs:78-138` - the tests module. `hit_with_material(normal, material)` builds a
  `HitRecord` literal at lines 83-90. The three tests are
  `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`,
  `a_metal_with_no_fuzz_reflects_about_the_normal` and
  `a_metal_reflection_into_the_surface_is_absorbed`.
- `src/main.rs:3-20` - the module list and imports. `material::{Lambertian, Metal}` is imported at
  line 16.
- `src/main.rs:22-26` - `WIDTH`, `HEIGHT`, `SAMPLES`, `SEED` and `MAX_BOUNCES`.
- `src/main.rs:30-46` - `ray_colour`, which reads `hit.material`, `hit.point` and the scattered ray.
- `src/main.rs:54-72` - `scene()` with the centre diffuse sphere, the ground diffuse sphere and the
  metal sphere.
- `src/main.rs:76-93` - `render(width, height, samples)`, its one `Rng::new(SEED)` and the jittered
  sample loop. This phase does not change it.
- `src/main.rs:95-121` - `to_byte`, `write_ppm` and `main`. This phase does not change them.
- `src/main.rs:123-144` - two tests, `the_top_row_is_sky` and
  `the_sample_count_changes_the_averaged_pixel`.
- Tests in `src/` total eight functions: material 3, `main.rs` 2, rng 1, sphere 2.
- `docs/requirements.md:6-19` - items 1 to 6. Item 4 states the glass behavior and that glass does
  not attenuate. Items 7 and 8 state the face side, ray-facing normal and texture coordinates.
- `README.md` shows `cargo run > image.ppm` and `cargo test`. The repository map in
  `AGENT-INSTRUCTIONS/LOCAL/project.md:5` names `material.rs` and the diffuse and metal materials.
  The map entry does not name glass, so the map line changes with this phase.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-Z1.md` - the target merged `HitRecord`, target
  shapes, glass contract and plan-a ownership. This is the authority for the converged record.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/done/A1-diffuse-and-metal-materials.md` - the frozen
  material, render and test contract this phase adapts.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/phases/done/B1-face-side-and-texture-coordinates.md` - the
  face-side and texture-coordinate contract the converged record reproduces.
- `src/hittable.rs`, `src/sphere.rs`, `src/material.rs`, `src/main.rs` - whole files. Every edit in
  this phase is here.
- `src/vec3.rs`, `src/ray.rs`, `src/rng.rs`, `src/camera.rs` - the vector operations, ray shape,
  seeded generator and camera the phase uses without changing them.
- `docs/requirements.md` items 1 to 8 - the behavior the glass and the record implement.
- `README.md` - the run commands. `AGENT-INSTRUCTIONS/LOCAL/project.md` - the repository map.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate.

**Build plan:**
1. `src/hittable.rs:9-16` - replace the record with the shared target shape:
   ```rust
   pub struct HitRecord {
       pub t: f64,
       pub point: Vec3,
       pub normal: Vec3,
       pub front_face: bool,
       pub u: f64,
       pub v: f64,
       pub material: Rc<dyn Material>,
   }
   ```
   Replace the doc comment with: `Where a ray hit a surface: the distance along the ray, the point,
   the normal against the ray, the face side, the texture coordinates and the material of the
   object.` Give `u` and `v` each an `#[allow(dead_code)]` attribute. Do not add the attribute to
   `point`, `normal`, `front_face` or `material`, and do not derive `Copy`.
2. `src/hittable.rs`, below the record - add the one constructor:
   ```rust
   impl HitRecord {
       /// A hit record whose normal faces against the ray, with the face side recorded.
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
3. `src/sphere.rs` - add `use std::f64::consts::PI;` beside `use std::rc::Rc;`.
4. `src/sphere.rs:44-50` - replace the literal construction with:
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
   The outward normal is unit length for a unit-radius sphere and is not normalised again. The
   record constructor owns the face side and the flip.
5. `src/material.rs:56-61` - keep `reflect` as it is. Add `refract` and `reflectance` beside it:
   ```rust
   /// The direction of `uv` refracted through a surface with normal `n`.
   fn refract(uv: Vec3, n: Vec3, etai_over_etat: f64) -> Vec3 {
       let cos_theta = (-uv).dot(n).min(1.0);
       let r_out_perp = (uv + n * cos_theta) * etai_over_etat;
       let r_out_parallel = n * -(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt();
       r_out_perp + r_out_parallel
   }

   /// Schlick's approximation of the reflection share for `cosine` and `refraction_index`.
   fn reflectance(cosine: f64, refraction_index: f64) -> f64 {
       let r0 = (1.0 - refraction_index) / (1.0 + refraction_index);
       r0 * r0 + (1.0 - r0 * r0) * (1.0 - cosine).powi(5)
   }
   ```
6. `src/material.rs`, after `Metal` and before `reflect` - add the glass material:
   ```rust
   /// A glass material that refracts and reflects by its refractive index.
   pub struct Dielectric {
       pub refractive_index: f64,
   }

   impl Dielectric {
       /// Create a glass material with the given refractive index.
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
           let direction = if cannot_refract || reflectance(cos_theta, refraction_ratio) > rng.next_f64() {
               reflect(unit_direction, hit.normal)
           } else {
               refract(unit_direction, hit.normal, refraction_ratio)
           };
           Some((Colour::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
       }
   }
   ```
   `hit.front_face` selects `1 / refractive_index` entering and `refractive_index` leaving.
   `hit.normal` always points against the ray and is the frame for both outcomes. The attenuation is
   white because glass does not attenuate. The total-internal-reflection branch draws no random
   value, because the `||` short-circuits.
7. `src/material.rs:83-90` - replace the test helper with a constructor call:
   ```rust
   fn hit_with_material(normal: Vec3, material: Rc<dyn Material>) -> HitRecord {
       let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
       HitRecord::new(&ray, 1.0, Vec3::new(0.0, 0.0, -1.0), normal, 0.0, 0.0, material)
   }
   ```
   `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface` and
   `a_metal_with_no_fuzz_reflects_about_the_normal` keep their bodies and still receive the front-face
   normal `(0, 0, 1)`.
8. `src/material.rs`, `a_metal_reflection_into_the_surface_is_absorbed` - adapt it to a reachable
   grazing fuzz case, with no new test function:
   ```rust
   let material: Rc<dyn Material> = Rc::new(Metal::new(albedo, 1.0));
   let ray_in = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, -0.001));
   let hit = HitRecord::new(
       &ray_in,
       1.0,
       Vec3::new(0.0, 0.0, -1.0),
       Vec3::new(0.0, 0.0, 1.0),
       0.0,
       0.0,
       Rc::clone(&material),
   );
   let mut rng = Rng::new(7);
   assert!(material.scatter(&ray_in, &hit, &mut rng).is_none());
   ```
   The ray-facing normal is `(0, 0, 1)`. The fuzzed reflection at this grazing angle points into the
   surface with the first accepted random unit vector from seed 7. The old back-side hit is not
   reachable through `HitRecord::new`.
9. `src/material.rs`, tests - add the three glass tests named in `Tests` below.
10. `src/main.rs:16` - change the import to `use material::{Dielectric, Lambertian, Metal};`.
11. `src/main.rs`, `scene()` after the metal sphere - add the glass sphere:
    ```rust
    world.add(Box::new(Sphere::new(
        Vec3::new(1.3, 0.55, -1.9),
        0.3,
        Rc::new(Dielectric::new(1.5)),
    )));
    ```
    The glass sphere intersects none of the other objects. Its centre is 1.674 from the centre
    sphere's centre (radii sum 0.8), 1.096 from the metal sphere's centre (radii sum 0.55), and
    101.06 from the ground sphere's centre (radii sum 100.3). Its lowest point is `y = 0.25`, above
    the ground surface at `y = -0.5`. Its nearest point to the triangle plane `z = -1` is 0.6 away,
    beyond its 0.3 radius.
12. `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - load the `my-workflow` skill first, because an edit
    under `AGENT-INSTRUCTIONS/` outside `PLANS/` is held otherwise. Then change the `material.rs` entry in the repository map
    from "(the `Material` trait and the diffuse and metal materials)" to "(the `Material` trait and
    the diffuse, metal and glass materials)". Keep the rest of the line unchanged.
13. `docs/requirements.md` item 4 already states the glass behavior, items 7 and 8 state the record,
    and item 14 states the quality bar. `README.md` stays accurate. Do not edit either file.
14. Do not create `src/plane.rs` or `src/triangle.rs`, do not add `mod plane` or `mod triangle`, and
    do not add either shape to `scene()`. The release resolution owns them.

**Callers / wiring to update:**
- `src/sphere.rs:45` - the only product `HitRecord` construction site changes to `HitRecord::new`.
- `src/material.rs:83-90` and the adapted metal test - the test construction sites change to
  `HitRecord::new`.
- `src/main.rs:16` - the material import gains `Dielectric`.
- `src/main.rs:54-72` - `scene()` gains the glass sphere.
- `sphere::Sphere::new` keeps its `(center, radius, material)` signature. Its callers in
  `src/main.rs` and `src/sphere.rs` tests do not change.
- `ray_colour` already reads `hit.material` and passes `hit` to `Material::scatter`. It does not
  change.
- `grep -rn "HitRecord {" src` finds only the `HitRecord` definition and no construction sites after
  this phase.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none. The hit record is an in-memory value.

**Touched files:**
<!-- touched-files:start -->
- `src/hittable.rs` - changed: the seven-field record, the one `HitRecord::new` constructor, `#[allow(dead_code)]` on `u` and `v` only.
- `src/sphere.rs` - changed: unit outward normal, latitude/longitude `(u, v)` and construction through `HitRecord::new`; `PI` import.
- `src/material.rs` - changed: `Dielectric`, `refract`, `reflectance`, the constructor-based test helper, the adapted metal-absorption test and three glass tests.
- `src/main.rs` - changed: `Dielectric` import and the glass sphere in `scene()`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: the `material.rs` repository-map entry also names glass.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only. No `unsafe`, and rendering stays
  single-threaded.
- `HitRecord::new` is the only constructor. Every shape passes a unit outward normal and never
  computes `front_face` or the ray-facing normal itself. Do not add a second constructor or a record
  literal in product code.
- The record is not `Copy`. Only `u` and `v` carry `#[allow(dead_code)]`.
- `Dielectric` uses `hit.front_face` for the refraction ratio and `hit.normal` as the frame. Do not
  derive an outward normal, add a face flag, clamp or validate `refractive_index`, split energy
  between reflection and refraction, tint the attenuation, or add dispersion or roughness.
- Keep `Lambertian` and `Metal` behavior unchanged. The test helper change and the adapted fuzz case
  do not change either material.
- All randomness goes through the one `Rng` passed to `scatter`; do not add a generator, an OS source
  or a time source.
- Do not add `src/plane.rs`, `src/triangle.rs`, their module declarations or their scene entries.
  The release resolution owns them.
- Do not change `render`, `ray_colour`, `sky_colour`, `to_byte`, `write_ppm`, `main`, the camera, the
  constants or the command line.
- Do not edit `docs/` or `README.md`. Do not edit `AGENT-INSTRUCTIONS/LOCAL/` except the one
  repository-map line in `project.md` named in step 12.
- Do not add more than the three glass test functions. Do not delete a test. Adapt existing tests
  first.
- Permanent code comments and docs never name a plan or a phase.

**Tests:**
- New: `src/material.rs`, `glass_refracts_a_ray_entering_the_surface`: a ray along the normal enters
  glass at index 1.5. With `Rng::new(7)` the refraction branch is chosen. The attenuation is
  `Colour::new(1.0, 1.0, 1.0)` and the scattered direction is `(0, 0, -1)` within `1e-9`.
- New: `src/material.rs`, `glass_reflects_a_ray_leaving_past_the_critical_angle`: a ray
  `(0.8, 0, 0.6)` leaves glass at index 1.5 through the outward normal `(0, 0, 1)`. The constructor
  makes it a back-face hit with normal `(0, 0, -1)`. The refraction ratio 1.5 with `sin_theta = 0.8`
  exceeds 1, so the scattered direction is `(0.8, 0, -0.6)` within `1e-9` and the attenuation is
  white.
- New: `src/material.rs`, `glass_reflects_at_a_grazing_angle_by_schlick`: a ray
  `(0.99498743710662, 0, -0.1)` enters glass at index 1.5 through `(0, 0, 1)`. The reflection share
  is about 0.607 and `Rng::new(42)` first draws about 0.339, so the scattered direction is
  `(0.99498743710662, 0, 0.1)` within `1e-9` and the attenuation is white.
- Changed: `src/material.rs`, `hit_with_material` builds through `HitRecord::new`.
- Changed: `src/material.rs`, `a_metal_reflection_into_the_surface_is_absorbed` uses fuzz 1.0, a
  grazing ray and `Rng::new(7)`. The test name, intent and function count stay the same.
- Unchanged: the other two material tests and both sphere tests keep their assertions.
- Test budget: 3 functions added, 0 deleted. The A2 glass tests fit the A2 cap of three new
  functions. The adapted metal test is a changed test, not a new function.
- Fast gate, run from the worktree with `~/.cargo/bin/cargo` because `cargo` is not on `PATH`:
  `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo clippy -- -D warnings`,
  `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gate: rendered image, required because a material and the scene change. Build once
  with `~/.cargo/bin/cargo build --release`, then run the binary directly so cargo's own
  standard-error lines stay out of the capture:
  ```sh
  target/release/toy-raytracer > /tmp/opencode/a2g-render.ppm
  ```
  The binary ignores arguments and renders the default 200 by 100 with `SAMPLES` rays per pixel.
  Convert the ASCII PPM to a PNG with a throwaway script under `/tmp/opencode` (never committed):
  ```python
  import struct, sys, zlib

  def chunk(kind, data):
      return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

  src, dst = sys.argv[1], sys.argv[2]
  with open(src) as f:
      tokens = f.read().split()
  assert tokens[0] == "P3"
  w, h, maximum = int(tokens[1]), int(tokens[2]), int(tokens[3])
  assert maximum == 255
  values = [int(token) for token in tokens[4:]]
  assert len(values) == w * h * 3
  raw = b"".join(b"\x00" + bytes(values[r * w * 3:(r + 1) * w * 3]) for r in range(h))
  png = b"\x89PNG\r\n\x1a\n"
  png += chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
  png += chunk(b"IDAT", zlib.compress(raw, 9))
  png += chunk(b"IEND", b"")
  open(dst, "wb").write(png)
  ```
  Run `python3 /tmp/opencode/ppm_to_png.py /tmp/opencode/a2g-render.ppm /tmp/opencode/a2g-render.png`,
  then open the PNG with the `read` tool and confirm the matte red centre sphere, the matte ground,
  the metal sphere at the right and the glass sphere at the upper right, separate from the other
  three. Render a second time to `/tmp/opencode/a2g-repeat.ppm` and confirm
  `cmp /tmp/opencode/a2g-render.ppm /tmp/opencode/a2g-repeat.ppm` prints nothing.
- Slow gate: none. The default render takes well under two minutes.
- Agent generation: not affected.

**Acceptance test:**
- **Executor:** agent.
- 1. Run `~/.cargo/bin/cargo build --release`, then `target/release/toy-raytracer > /tmp/opencode/a2g-accept.ppm`.
  Expect exit status 0 and a `P3` file of 200 by 100.
- 2. Convert the PPM with the script from the conditional gate and open
  `/tmp/opencode/a2g-accept.png` with the `read` tool. Confirm the sky gradient, the matte red centre
  sphere, the matte ground, the metal sphere at the right and the glass sphere centred near column
  134 and row 35, separated from the centre sphere, the metal sphere and the ground. Confirm no
  triangle or plane appears on this branch.
- 3. Use the placement values from step 11 and confirm the glass sphere intersects none of the other
  objects: centre distance 1.674 against radii sum 0.8, metal distance 1.096 against radii sum 0.55,
  ground distance 101.06 against radii sum 100.3, lowest point `y = 0.25` above the ground surface
  `y = -0.5`, and nearest point to the triangle plane `z = -1` at 0.6 beyond the 0.3 radius.
- 4. Render a second time to `/tmp/opencode/a2g-accept-repeat.ppm` and expect
  `cmp /tmp/opencode/a2g-accept.ppm /tmp/opencode/a2g-accept-repeat.ppm` to print nothing.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (standard) are satisfied.
- [ ] `HitRecord` has `t`, `point`, `normal`, `front_face`, `u`, `v` and `material`, is not `Copy`,
  and only `u` and `v` carry `#[allow(dead_code)]`.
- [ ] `HitRecord::new(ray, t, point, outward_normal, u, v, material)` is the only constructor and it
  sets `front_face = ray.direction.dot(outward_normal) < 0.0` and flips the normal on a back face.
- [ ] `Sphere::hit` passes a unit outward normal and latitude/longitude `(u, v)` to the constructor,
  and no shape computes the face side or the flip.
- [ ] `Dielectric` uses `hit.front_face` and `hit.normal`, applies Snell's law, total internal
  reflection and Schlick's approximation, and returns white attenuation.
- [ ] The glass sphere is in `scene()` at `(1.3, 0.55, -1.9)` with radius 0.3 and intersects none of
  the other scene objects or the released triangle position.
- [ ] Named tests pass. Test budget: 3 added, 0 deleted, 1 adapted.
- [ ] Fast phase gate passes, and the rendered image shows the four spheres with no intersection.
- [ ] `docs/requirements.md` and `README.md` carry no edit and remain accurate. The
  `AGENT-INSTRUCTIONS/LOCAL/project.md` repository map names the glass material.
- [ ] No plane or triangle module, scene entry or `mod` declaration is added.
- [ ] No dependency, `unsafe`, thread, second generator or second record constructor is added.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists. The agent-run `Acceptance test` steps have passing
  evidence.
- [ ] On passing evidence: compress this file into `phases/done/A2g-glass.md` (frozen contract only)
  and flip the `A2g` status row to `done`. The plan-a orchestrator sets the held `A2` row to
  `not applicable` when it records this resolution phase.

**Exit:** plan-a's record carries the face side, the ray-facing normal, texture coordinates and the
material through one constructor, `Dielectric` refracts and reflects by Snell's law, total internal
reflection and Schlick's approximation, and the rendered image shows a glass sphere that intersects
none of the other objects.
