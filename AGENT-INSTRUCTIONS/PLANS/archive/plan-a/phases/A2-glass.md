## Phase A2 - Glass

**Status:** active.
**Depends on:** A1 (frozen contract: `Material` trait, `HitRecord` carrying `Rc<dyn Material>`, the outward-normal record, `Sphere::new(center, radius, material)`, the bounce loop, the one seeded generator and the scene).
**Scope:** add a `Dielectric` material to `src/material.rs` (Snell's law, total internal reflection, Schlick's approximation) that tells entering from leaving from the ray direction and the outward normal, and add one glass sphere to the scene in `src/main.rs`. The material does not attenuate. The geometry plan's face-side change is not part of this phase.
**Gate level:** standard - bounded runtime behaviour (one material plus one scene object), no durable state, config, security or data-access seam; targeted material tests plus the fast gate, the rendered-image conditional gate and the repository-map update are enough.
**Simplicity statement:** this phase handles exactly one transparent material and one extra scene object. It does not add a front-face flag to the hit record, change the normal convention, handle dispersion, absorption, roughness, or glass tinting, add sampling or jitter, or touch the command line or output format. The refractive index is a scene literal with no validation. No defensive branch, fallback direction or duplicate scatter path is added; the existing private `reflect` helper is reused.

**Current state (verified):**
- `src/material.rs:8-12` - `pub trait Material { fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>; }`; `Some((attenuation, scattered))` multiplies the running colour and starts the scattered ray at `hit.point`; `None` means absorbed.
- `src/material.rs:14-30` - `Lambertian { pub albedo: Colour }` with `new(albedo)`.
- `src/material.rs:32-54` - `Metal { pub albedo: Colour, pub fuzz: f64 }` with `new(albedo, fuzz)`.
- `src/material.rs:56-58` - `fn reflect(v: Vec3, n: Vec3) -> Vec3 { v - n * (2.0 * v.dot(n)) }`, private to the module and available to a new material in the same file.
- `src/material.rs:60-72` - `fn random_unit_vector(rng: &mut Rng) -> Vec3`.
- `src/material.rs:74-126` - the tests module with the shared `fn record(normal: Vec3) -> HitRecord` helper (t: 1.0, point `(0,0,-1)`, the given normal, a `Lambertian` material the `Dielectric` ignores).
- `src/hittable.rs:9-16` - `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub material: Rc<dyn Material> }`; there is no front-face flag.
- `src/sphere.rs:45-50` - `normal: (point - self.center) / self.radius`, the outward normal from the sphere centre; `material: Rc::clone(&self.material)`.
- `src/main.rs:5` - `mod material;`; `src/main.rs:16` - `use material::{Lambertian, Metal};`.
- `src/main.rs:22-25` - `const WIDTH: usize = 200; const HEIGHT: usize = 100; const SEED: u64 = 7; const MAX_BOUNCES: usize = 50;`.
- `src/main.rs:53-71` - `fn scene() -> HittableList` adds the matte centre sphere, the matte ground and the metal sphere at `(0.85, -0.25, -1.3)` radius `0.25`.
- `src/main.rs:74-87` - `fn render(width: usize, height: usize) -> Vec<Colour>` creates one `Rng::new(SEED)` and passes `&mut rng` to `ray_colour`; `src/main.rs:89-91` - `to_byte` applies gamma 2.
- `src/rng.rs:7-22` - `Rng::new(seed: u64)`, `next_u64(&mut self) -> u64`, `next_f64(&mut self) -> f64` in 0..1.
- `src/vec3.rs:12-80` - `Vec3::new`, `dot`, `length`, `unit`, and operators `Add`, `Sub`, `Neg`, `Mul<f64>`, `Mul<Vec3>`, `Div<f64>`; `Colour` is `Vec3`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map line reads `material.rs` (the `Material` trait and the diffuse and metal materials).

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - hard invariants: no dependency, reproducible randomness from `src/rng.rs` under a fixed seed, single-threaded, no `unsafe`; one concept per module, materials shared as `Rc<dyn Material>`.
- `docs/requirements.md` item 4 - glass refracts by its refractive index using Snell's law, reflects on total internal reflection, chooses reflection by Schlick's approximation otherwise, and does not attenuate.
- `src/material.rs`, `src/hittable.rs`, `src/sphere.rs`, `src/main.rs`, `src/rng.rs`, `src/vec3.rs`, `src/ray.rs` - the exact signatures above; use them and add nothing else.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate, the rendered-image conditional gate and its command.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the new struct's doc comment and the new test names.

**Build plan:**
1. `src/material.rs` - add `Dielectric` after the `Metal` implementation and before `reflect`, and add its two helpers after `reflect`:
   - `/// A transparent material that refracts by its refractive index and reflects at grazing angles.`
     `pub struct Dielectric { pub refractive_index: f64 }` with
     `pub fn new(refractive_index: f64) -> Self { Dielectric { refractive_index } }`.
   - `impl Material for Dielectric`, body exactly:
     ```rust
     fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)> {
         let front_face = ray_in.direction.dot(hit.normal) < 0.0;
         let normal = if front_face { hit.normal } else { -hit.normal };
         let refraction_ratio = if front_face {
             1.0 / self.refractive_index
         } else {
             self.refractive_index
         };
         let unit_direction = ray_in.direction.unit();
         let cos_theta = (-unit_direction).dot(normal).min(1.0);
         let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();
         let cannot_refract = refraction_ratio * sin_theta > 1.0;
         let direction =
             if cannot_refract || schlick(cos_theta, refraction_ratio) > rng.next_f64() {
                 reflect(unit_direction, normal)
             } else {
                 refract(unit_direction, normal, refraction_ratio)
             };
         Some((Vec3::new(1.0, 1.0, 1.0), Ray::new(hit.point, direction)))
     }
     ```
     `normal` is the outward normal flipped to face against the incoming ray. `front_face` is true when the ray enters the surface. The attenuation is white because glass does not attenuate.
   - `fn refract(v: Vec3, n: Vec3, eta: f64) -> Vec3`, body exactly:
     ```rust
     let cos_theta = (-v).dot(n).min(1.0);
     let r_out_perp = (v + n * cos_theta) * eta;
     let r_out_parallel = n * -(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt();
     r_out_perp + r_out_parallel
     ```
   - `fn schlick(cosine: f64, refraction_ratio: f64) -> f64`, body exactly:
     ```rust
     let r0 = (1.0 - refraction_ratio) / (1.0 + refraction_ratio);
     let r0 = r0 * r0;
     r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
     ```
   - Do not add any other helper, field or random source. Do not duplicate `reflect`.
2. `src/main.rs` - wire the material and the scene object:
   - import line 16 becomes `use material::{Dielectric, Lambertian, Metal};`.
   - `scene()` gains one object appended after the metal sphere, keeping the existing order:
     ```rust
     world.add(Box::new(Sphere::new(
         Vec3::new(-0.9, -0.3, -1.2),
         0.2,
         Rc::new(Dielectric::new(1.5)),
     )));
     ```
     The glass sphere sits on the left of the matte centre sphere: its bottom is at y = -0.5 and it clears the centre sphere and the metal sphere. Its bottom is at the same level as the metal sphere's bottom, so it rests on the ground the same way. Keep the literal refractive index `1.5`.
   - No other change to `main.rs`: `ray_colour`, `render`, `to_byte` and `write_ppm` stay as they are.
3. Tests - see the Tests section; add the two new tests to the `src/material.rs` tests module, reusing the existing `record` helper.
4. `AGENT-INSTRUCTIONS/LOCAL/project.md` - repository map: load the `my-workflow` skill first (edits under `AGENT-INSTRUCTIONS/` outside `PLANS/` are held otherwise), then change the `material.rs` parenthetical to `(the \`Material\` trait and the diffuse, metal and glass materials)`, keeping the rest of the line and file unchanged.

**Callers / wiring to update:**
- `src/main.rs:16` - the `material` import gains `Dielectric`.
- `src/main.rs:53-71` `scene()` - adds the glass sphere; its only caller is `render()`.
- `src/material.rs` - `reflect` is called by the new `Dielectric`; the trait method is called only through `hit.material.scatter` in `src/main.rs:34`, which needs no change.
- No other caller of `Sphere::new`, `Material`, `HitRecord` or `render` exists (grep the tree).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or CLI option. The refractive index and the scene placement stay literals.
- Retained records and their named consumer/owner: none. Nothing is logged, stored or hashed.

**Touched files:**
<!-- touched-files:start -->
- `src/material.rs` - changed: adds `Dielectric`, `refract`, `schlick` and two tests; reuses `reflect`.
- `src/main.rs` - changed: imports `Dielectric` and adds one glass sphere to `scene()`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: repository map names the glass material.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only.
- All randomness goes through the one `Rng` in `render` via `next_f64`; never call an OS or time source, never re-seed per pixel, never add a second generator.
- Single-threaded, no `unsafe`.
- Do not add a front-face field to `HitRecord` or change the outward normal; `Dielectric` derives entering and leaving from `ray_in.direction.dot(hit.normal)` and flips its own copy of the normal.
- Do not attenuate: the returned attenuation is `Vec3::new(1.0, 1.0, 1.0)`.
- Do not clamp, validate or debug-print the refractive index or the bounce count; no fallback direction.
- Do not duplicate `reflect`, `random_unit_vector` or the sky colour.
- No second scatter path or per-material special case in `main.rs`; the loop knows only `Material`.
- No sampling/jitter, command line, PNG writer, progress output, new object type or bounding box - later phases own those.
- Permanent code comments and docs never mention a plan or phase.

**Tests:**
- New: `src/material.rs` - `a_glass_ray_leaving_at_a_steep_angle_is_totally_reflected`:
  `Dielectric::new(1.5)`, `record(Vec3::new(0.0, 0.0, 1.0))`, ray origin `(0,0,0)`, direction
  `Vec3::new(0.0, 0.8, 0.6)` (a unit vector with a positive dot against the outward normal, so the ray leaves
  the surface at 53 degrees, above the 41.8 degree critical angle), `Rng::new(7)`; `scatter` returns
  `Some`; the attenuation is `Vec3::new(1.0, 1.0, 1.0)`; the scattered direction equals
  `Vec3::new(0.0, 0.8, -0.6)` within `1e-9` per component; the scattered origin equals the hit point.
- New: `src/material.rs` - `a_glass_ray_entering_straight_on_stays_on_the_normal`:
  `Dielectric::new(1.5)`, `record(Vec3::new(0.0, 0.0, 1.0))`, ray direction `(0,0,-1)`, `Rng::new(7)`;
  `scatter` returns `Some`; the attenuation is white; the scattered direction has `x` and `y` within
  `1e-9` of zero and `z` within `1e-9` of either `1.0` or `-1.0` (the reflection and refraction branches
  both stay on the normal, so the assertion does not depend on the seed's value).
- Kept unchanged: every existing test in `src/material.rs`, `src/sphere.rs`, `src/main.rs` and `src/rng.rs`.
- Budget: 2 new test functions, 0 deleted; no other test is added (REPO-RULES §3a cap is 3, not a quota).
- Fast gate: `~/.cargo/bin/cargo test material`, `~/.cargo/bin/cargo test`, then
  `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`,
  `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image - required, because a material and the scene changed; agent generation -
  not affected, not run.
- Slow gate (>2 minutes): none; the render of 200x100 pixels finishes in seconds.

**Acceptance test:**
- **Executor:** agent (all steps run from this worktree with the available tools).
- Rendered image and reproducibility:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a2.ppm` and again
     `~/.cargo/bin/cargo run --release > /tmp/opencode/a2-repeat.ppm`; `cmp /tmp/opencode/a2.ppm /tmp/opencode/a2-repeat.ppm`
     must print nothing (same bytes).
  2. Convert for viewing with a throwaway stdlib script in `/tmp/opencode` (never committed or added to the
     repository). Write `/tmp/opencode/ppm2png.py` with exactly this content:
     ```python
     import struct, sys, zlib

     def read_ppm(path):
         tokens = []
         with open(path) as handle:
             for line in handle:
                 tokens.extend(line.split("#", 1)[0].split())
         assert tokens[0] == "P3"
         width, height, top = int(tokens[1]), int(tokens[2]), int(tokens[3])
         values = [int(v) for v in tokens[4:]]
         assert top == 255 and len(values) == width * height * 3
         return width, height, values

     def chunk(kind, data):
         return (struct.pack(">I", len(data)) + kind + data
                 + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF))

     width, height, values = read_ppm(sys.argv[1])
     raw = b"".join(
         b"\x00" + bytes(values[y * width * 3 + x * 3 + c]
                         for x in range(width) for c in range(3))
         for y in range(height)
     )
     with open(sys.argv[2], "wb") as out:
         out.write(b"\x89PNG\r\n\x1a\n")
         out.write(chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)))
         out.write(chunk(b"IDAT", zlib.compress(raw)))
         out.write(chunk(b"IEND", b""))
     ```
     Run `python3 /tmp/opencode/ppm2png.py /tmp/opencode/a2.ppm /tmp/opencode/a2.png`, then open
     `/tmp/opencode/a2.png` with the file-read image viewer.
  3. Expected picture: the sky gradient, the grey ground, the matte red-brown centre sphere and the grey
     metal sphere on the right are unchanged; a small glass sphere on the left shows a refracted,
     upside-down view of the sky and ground inside it, with a sharp bright rim where it reflects and no
     black holes or NaN speckles. Some grain is expected at one sample per pixel; sampling is a later
     phase.
- If step 2's viewer is unavailable, say so and report the failure instead of claiming the image looks
  right; do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/material.rs` has exactly the `Material` trait, `Lambertian`, `Metal`, `Dielectric`, `reflect`, `refract`, `schlick` and `random_unit_vector`; `Dielectric` adds no record field and returns a white attenuation.
- [ ] `HitRecord` still has no front-face flag and its normal is the outward normal; the glass sphere is in `scene()` and no other scene object changed.
- [ ] All randomness comes from the single `Rng` seeded with `SEED`; the render is reproducible.
- [ ] `Cargo.toml` still has no dependency and `src/` has no `unsafe`.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 2 added and 0 deleted test functions.
- [ ] `docs/requirements.md` and `README.md` are still accurate (no wording change is needed); the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names the glass material; no new or changed page or comment refers to a plan (the pre-existing `src/vec3.rs` comment stays recorded in `docs-pass.md` for the release).
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision plus tested head SHA, command results, omitted conditional gates with reasons, test-budget line); user test evidence is the two-step render check above.
- [ ] On passing evidence: compress this file into `phases/done/A2-glass.md` (frozen contract only) and flip the `full-plan.md` A2 row to `done`.

**Exit:** a glass sphere in the scene refracts by Snell's law, reflects on total internal reflection and by Schlick's approximation otherwise, does not attenuate, and the rendered image shows a small glass sphere on the left beside the matte and metal spheres.
