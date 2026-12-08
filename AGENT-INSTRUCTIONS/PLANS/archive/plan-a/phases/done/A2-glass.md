## Phase A2 - Glass

**Status:** done.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`, commit `10dca72`).
**Gate level:** standard.

**Contract:**
- `src/material.rs` adds `Dielectric { pub refraction_index: f64 }`, `Dielectric::new(refraction_index: f64) -> Self`, and `impl Material for Dielectric`, after `Metal` and before the private helpers.
- `Dielectric::scatter` returns attenuation `Colour::new(1.0, 1.0, 1.0)` and a ray from `hit.point`. The index ratio is `1.0 / refraction_index` when `hit.front_face` is true and `refraction_index` otherwise.
- The scatter direction reflects by `reflect(unit_direction, hit.normal)` when `ratio * sin_theta > 1.0` (total internal reflection) or when `reflectance(cos_theta, ratio) > rng.next_f64()`, and refracts by `refract(unit_direction, hit.normal, ratio)` otherwise. The random draw happens only on the path that evaluates Schlick's approximation.
- Two private helpers sit beside `reflect` and `random_unit_vector`: `refract(uv: Vec3, n: Vec3, ratio: f64) -> Vec3` applying Snell's law, and `reflectance(cosine: f64, ratio: f64) -> f64` applying Schlick's approximation.
- `HitRecord` in `src/hittable.rs` is `{ t: f64, point: Vec3, normal: Vec3, material: Rc<dyn Material>, front_face: bool }` and is not `Copy`. `normal` faces the ray. There is no `u`, `v` or constructor on this branch.
- `Sphere::hit` computes `outward_normal = (point - self.center) / self.radius`, `front_face = ray.direction.dot(outward_normal) < 0.0`, and returns `outward_normal` when `front_face` is true and `-outward_normal` otherwise. `front_face` is true when the ray comes from outside the sphere.
- `scene()` adds one glass sphere after the metal sphere: centre `(-0.85, -0.25, -1.3)`, radius `0.25`, `Rc::new(Dielectric::new(1.5))`. The centre, ground and metal spheres are unchanged.
- The rendered image shows a clear glass sphere on the left that bends the background near its rim and has a bright rim. The matte centre sphere, grey ground and metal sphere on the right keep their look. Two runs of the same code produce identical bytes.

**Invariants kept:**
- `Cargo.toml` has no dependency, `src/` has no `unsafe`, and rendering is single-threaded.
- All randomness comes from the one `Rng` seeded with `SEED` in `render`; `Dielectric` draws only `rng.next_f64()`.
- Every object in `scene()` owns an `Rc<dyn Material>`, and the render loop knows only `Material::scatter`.
- The face side is computed only in `Sphere::hit`. `Dielectric` reads `hit.front_face` and never re-derives it, and no material carries a face flag.

**Tests:**
- `src/material.rs` - `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`, `a_metal_with_no_fuzz_reflects_about_the_normal`, `a_metal_reflection_into_the_surface_is_absorbed`, `a_glass_ray_beyond_the_critical_angle_is_reflected`, `a_glass_ray_entering_at_an_angle_bends_towards_the_normal`. The `a_hit` helper sets `front_face: true`; the `an_inside_hit` helper sets `front_face: false`.
- `src/sphere.rs` - `a_ray_through_the_center_hits_the_near_surface` (also asserts `front_face`), `a_ray_from_inside_hits_the_inner_face_with_a_ray_facing_normal`, `a_ray_beside_the_sphere_misses`.
- `src/main.rs` - `the_top_row_is_sky`. `src/rng.rs` - `the_same_seed_gives_the_same_sequence`.
- Three test functions are added, none is deleted, and `a_ray_through_the_center_hits_the_near_surface` gains one assertion.

**Files:** `src/material.rs`, `src/hittable.rs`, `src/sphere.rs` and `src/main.rs`; `AGENT-INSTRUCTIONS/LOCAL/project.md` (its `src/` repository map names the diffuse, metal and glass materials). No `docs/` page changes: `docs/requirements.md` and `README.md` are accurate.

**Guarantees later phases rely on:**
- A3 extends `render` with a sample count, averages rays jittered inside each pixel, and passes the same single `Rng` to every `ray_colour` call.
- `Dielectric` reads `hit.front_face` and the ray-facing `hit.normal`. The release merge with plan-b B1 uses the shared target shape in `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`: B1's `u`, `v` and constructor plus this branch's `material` field, with `material` passed to the constructor.
