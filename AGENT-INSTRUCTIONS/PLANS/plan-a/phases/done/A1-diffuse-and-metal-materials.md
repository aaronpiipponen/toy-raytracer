## Phase A1 - Diffuse and metal materials

**Status:** done.
**Depends on:** none.
**Gate level:** standard.

**Contract:**
- `src/material.rs` holds the `Material` trait, `Lambertian`, `Metal`, and the private `reflect` and
  `random_unit_vector` helpers.
- `Material::scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>`
  returns the attenuation multiplied into the running colour and a scattered ray that starts at
  `hit.point`, or `None` when the surface absorbs the ray.
- `Lambertian::new(albedo: Colour)` always returns `Some`, with attenuation equal to the albedo and
  direction `hit.normal + random_unit_vector(rng)`. The direction is not normalized.
- `Metal::new(albedo: Colour, fuzz: f64)` reflects `ray_in.direction.unit()` about `hit.normal`,
  adds `random_unit_vector(rng) * fuzz`, and returns `None` when `scattered.dot(hit.normal) <= 0.0`.
  The fuzz factor is a scene literal in 0..=1 and is not clamped.
- `random_unit_vector` draws `Vec3::new(2.0 * rng.next_f64() - 1.0, ...)` three times, rejects a
  point whose squared length is not in `1e-12 < len_squared <= 1.0`, and returns `p.unit()`. It is the
  one random source for both materials.
- `HitRecord` in `src/hittable.rs` is
  `{ t: f64, point: Vec3, normal: Vec3, material: Rc<dyn Material> }` and is not `Copy`.
  `HittableList::hit` reads the limit through `nearest.as_ref().map_or(t_max, |hit| hit.t)`.
- `Sphere` is `{ center: Vec3, radius: f64, material: Rc<dyn Material> }`, built with
  `Sphere::new(center, radius, material)`; `Sphere::hit` clones the material into the record.
- `src/main.rs` has `mod material;` and the bare `mod rng;`. Its imports are
  `use material::{Lambertian, Metal};`, `use rng::Rng;` and `use std::rc::Rc;`. The `Material` trait
  is not imported, because `hit.material.scatter(...)` resolves through the `Rc<dyn Material>`
  receiver and an unused import fails `cargo clippy -- -D warnings`.
- `ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour` starts from white and
  iterates `MAX_BOUNCES = 50` times, multiplying the running colour by each attenuation. An absorbed
  ray and a ray that reaches the bounce limit both return black. A ray that hits nothing returns
  `colour * sky_colour(&ray)`, and `sky_colour` holds the single sky-gradient expression.
- `render` creates one `Rng::new(SEED)` with `SEED = 7` before the pixel loops and passes it to every
  `ray_colour` call.
- `to_byte(channel)` is `(255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8`, so output carries gamma 2.
- `scene()` adds, in order: the centre sphere at `(0.0, 0.0, -1.0)`, radius 0.5, `Lambertian` albedo
  `(0.7, 0.3, 0.3)`; the ground at `(0.0, -100.5, -1.0)`, radius 100.0, `Lambertian` albedo
  `(0.8, 0.8, 0.8)`; the metal sphere at `(0.85, -0.25, -1.3)`, radius 0.25, `Metal` albedo
  `(0.8, 0.8, 0.8)` with fuzz 0.3.
- The rendered image shows the matte centre sphere and ground and the metal sphere on the right. Two
  runs of the same code produce identical bytes.

**Invariants kept:**
- `Cargo.toml` has no dependency, `src/` has no `unsafe`, and rendering is single-threaded.
- Every object in `scene()` owns an `Rc<dyn Material>`, and the render loop knows only
  `Material::scatter`.
- All randomness comes from the one `Rng` seeded with `SEED`.

**Tests:**
- `src/material.rs` - `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`,
  `a_metal_with_no_fuzz_reflects_about_the_normal`,
  `a_metal_reflection_into_the_surface_is_absorbed`; the module's `a_hit` helper builds the record.
- `src/sphere.rs` - both tests pass a `Lambertian` through their `Sphere::new` calls.
- `src/main.rs` - `the_top_row_is_sky`.
- Three test functions are added and `the_center_pixel_shows_the_sphere_facing_the_camera` is
  deleted.

**Files:** `src/material.rs` (created), `src/hittable.rs`, `src/sphere.rs`, `src/main.rs`, and
`AGENT-INSTRUCTIONS/LOCAL/project.md` (its `src/` repository map names `material.rs`). No `docs/`
page changes: `docs/requirements.md` and `README.md` are accurate.

**Guarantees later phases rely on:**
- A2 adds `Dielectric` to `src/material.rs`. The shared face-side shape is settled in
  `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`: A2 gives `HitRecord` a `front_face` field and
  makes `Sphere::hit` face `normal` against the ray, and glass reads `front_face`.
- A3 extends `render` with a sample count, averages rays jittered inside each pixel, and passes the
  same single `Rng` to every `ray_colour` call.
