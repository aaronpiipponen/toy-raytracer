## Phase B2 - Planes and triangles

**Status:** active.
**Depends on:** B1 (`phases/done/B1-face-side-and-texture-coordinates.md`): every hit goes through `HitRecord::new`.
**Scope:** add an infinite plane shape and a triangle shape, each returning a `HitRecord` with face side and texture coordinates, and place one triangle in the fixed scene. No bounding boxes, materials, command line or output-format work.
**Gate level:** standard - two new shape modules and a changed fixed scene, with bounded runtime behavior and no config, schema or security surface.
**Simplicity statement:** a zero-length plane normal, a degenerate (zero-area) triangle, a ray parallel to either shape, or a ray that misses is simply `None`; no epsilon tuning, recovery, or degenerate-geometry repair beyond the `t` interval check is added. `Vec3::cross` loses its dead-code allowance because the triangle uses it; no other legacy or defensive code exists to delete.

**Current state (verified):**
- `src/hittable.rs` - `HitRecord { t, point, normal, front_face, u, v }`; `HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64) -> HitRecord` sets `front_face = ray.direction.dot(outward_normal) < 0.0` and flips `normal` against the ray. `Hittable::hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>`.
- `src/sphere.rs` - `Sphere::hit` builds its record through `HitRecord::new`; its unit test `a_ray_from_inside_the_sphere_hits_the_back_face` fixes the back-face behavior this phase must not change.
- `src/vec3.rs` - `Vec3` has `new`, `dot`, `cross`, `length`, `unit`, `Add`, `Sub`, `Neg`, `Mul<f64>`, `Mul<Vec3>` and `Div<f64>`. `cross` is `#[allow(dead_code)] pub fn cross(self, other: Vec3) -> Vec3` with a comment that names the plan; the triangle uses it now.
- `src/ray.rs` - `Ray { origin, direction }`, `Ray::new`, `Ray::at(t)`.
- `src/main.rs` - `mod camera; mod hittable; mod ray; mod rng; mod sphere; mod vec3;`; `scene()` adds the two spheres; `ray_colour` colours a hit by `(hit.normal + Vec3::new(1.0, 1.0, 1.0)) * 0.5`; `render(WIDTH, HEIGHT)` pushes pixels row by row from the top, so pixel index `row_from_top * WIDTH + column`; tests `the_center_pixel_shows_the_sphere_facing_the_camera` and `the_top_row_is_sky` live in its `tests` module.
- `src/camera.rs` - viewport height 2 at `z = -1`, so a point `(x, y, -2)` maps to `u = x / 4.0 + 0.5` and `v = y / 4.0 + 0.5`.
- `docs/requirements.md` items 8 and 9 already state plane and triangle texture coordinates and geometry; no docs page changes in this phase.

**Read first (do not invent):**
- `src/hittable.rs` - `HitRecord::new` is the only construction site of a hit; every shape must use it.
- `src/vec3.rs` - `cross(self, other: Vec3) -> Vec3` and `unit(self) -> Vec3`, the only vector operations the new shapes need.
- `src/sphere.rs` - the pattern for computing `outward_normal`, `u`, `v` before calling `HitRecord::new`.
- `src/main.rs` - `scene()`, `render()`'s row order, and the `tests` module.
- `docs/requirements.md` - items 8 and 9 for the exact texture and geometry requirements.

**Build plan:**
1. `src/plane.rs` (create) - module doc `//! Infinite planes.`; `pub struct Plane { pub point: Vec3, pub normal: Vec3 }`; `impl Plane { pub fn new(point: Vec3, normal: Vec3) -> Self { Plane { point, normal: normal.unit() } } }`. Store the normal already normalized so `hit` does not re-normalize it.
2. `src/plane.rs`, `impl Hittable for Plane`, `fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>`:
   - `let denominator = self.normal.dot(ray.direction);` return `None` when `denominator == 0.0` (ray parallel to the plane).
   - `let t = (self.point - ray.origin).dot(self.normal) / denominator;` return `None` unless `t > t_min && t < t_max`.
   - `let point = ray.at(t);`
   - `let reference = if self.normal.x.abs() < 0.9 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) };` then `let u_axis = self.normal.cross(reference).unit();` and `let v_axis = self.normal.cross(u_axis);`. Put this in a private method `fn texture_axes(&self) -> (Vec3, Vec3)`.
   - `let u = point.dot(u_axis).rem_euclid(1.0);` and `let v = point.dot(v_axis).rem_euclid(1.0);`
   - `Some(HitRecord::new(ray, t, point, self.normal, u, v))`.
   For a normal `(0, 0, 1)` this yields `u_axis = (0, 1, 0)` and `v_axis = (-1, 0, 0)`, so `u` is the hit `y` modulo 1 and `v` is minus the hit `x` modulo 1.
3. `src/triangle.rs` (create) - module doc `//! Triangles.`; `pub struct Triangle { pub a: Vec3, pub b: Vec3, pub c: Vec3 }`; `impl Triangle { pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Self { Triangle { a, b, c } } }`.
4. `src/triangle.rs`, `impl Hittable for Triangle`, `fn hit(...) -> Option<HitRecord>` using Möller-Trumbore:
   - `let edge1 = self.b - self.a; let edge2 = self.c - self.a;`
   - `let h = ray.direction.cross(edge2); let determinant = edge1.dot(h);` return `None` when `determinant == 0.0`.
   - `let inverse = 1.0 / determinant; let offset = ray.origin - self.a;`
   - `let u = inverse * offset.dot(h);` return `None` unless `0.0..=1.0` contains `u`.
   - `let q = offset.cross(edge1); let v = inverse * ray.direction.dot(q);` return `None` when `v < 0.0 || u + v > 1.0`.
   - `let t = inverse * edge2.dot(q);` return `None` unless `t > t_min && t < t_max`.
   - `let outward_normal = edge1.cross(edge2).unit();`
   - `Some(HitRecord::new(ray, t, ray.at(t), outward_normal, u, v))`.
5. `src/vec3.rs` - delete the `// For the triangle normals the geometry plan adds.` comment and the `#[allow(dead_code)]` attribute above `pub fn cross`; keep the function body unchanged.
6. `src/main.rs` - add `// The fixed scene places no plane; the shape's tests cover it.` above `#[allow(dead_code)] mod plane;`, add `mod triangle;` in the existing alphabetical module list, and import `triangle::Triangle`. Reword the `rng` module comment from `// Seeded randomness for the scattering and sampling the plans add.` to `// Seeded randomness for scattering and sampling.` so no code comment names a plan. In `scene()` add one triangle after the spheres:
   `world.add(Box::new(Triangle::new(Vec3::new(-1.2, 1.2, -2.0), Vec3::new(1.2, 1.2, -2.0), Vec3::new(0.0, 2.0, -2.0))));`
   Its outward normal is `(0, 0, 1)`, it faces the camera, and it renders in the upper centre above the sphere.
7. Tests - the three functions listed under **Tests**.
8. Docs - none; `docs/requirements.md` already describes this behavior.

**Callers / wiring to update:**
- `src/main.rs` module list and `use` statements - declare and import `plane` and `triangle`.
- `src/main.rs::scene()` - add the triangle above; the two spheres stay.
- `src/vec3.rs::cross` - becomes live product code; remove the dead-code allowance and the plan-naming comment.
- No other caller of `HitRecord`, `Hittable` or `Sphere` changes.

**Config / schema / migrations:**
- None. `Cargo.toml` gains no dependency.
- Retained records and their named consumer/owner: none added; the hit record fields already have their owner and consumers.

**Touched files:**
<!-- touched-files:start -->
- `src/plane.rs` - created: the `Plane` shape, its `hit` and texture axes.
- `src/triangle.rs` - created: the `Triangle` shape and its Möller-Trumbore `hit`.
- `src/vec3.rs` - changed: `cross` loses its dead-code allowance and plan-naming comment.
- `src/main.rs` - changed: declares and imports the new modules, rewords the `rng` module comment, adds a triangle to `scene()`, adds one render test.
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add a dependency to `Cargo.toml` (domain invariant 1); both shapes use only the standard library and `Vec3`.
- Every shape builds its record through `HitRecord::new`; do not construct `HitRecord { .. }` literally or set a normal facing along the ray.
- Do not change `HitRecord`, `Sphere`'s hit or texture coordinates, `HittableList`, `ray_colour`, `Camera`, `render`'s loop, the output or `src/rng.rs`.
- Do not add bounding boxes, box tests, materials/scattering, command-line parsing, PNG output, or a plane in the scene; those are later phases.
- Do not introduce any randomness (domain invariant 2) or change render dimensions.
- Do not leave a plan reference, history or phase id in a code comment; `src/vec3.rs` and the `rng` comment in `src/main.rs` are the stale comments this phase removes.
- Do not delete or weaken an existing test; do not add more than the three tests below.

**Tests:**
- New/changed/deleted: `src/plane.rs` - `a_ray_hits_the_plane_with_texture_coordinates`: `Plane::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 1.0))`; ray `Ray::new(Vec3::new(0.25, 0.3, 0.0), Vec3::new(0.0, 0.0, -1.0))`; assert `t == 2.0`, `normal == Vec3::new(0.0, 0.0, 1.0)`, `front_face`, `u == 0.3`, `v == 0.75` (float comparisons within `1e-9`).
- New/changed/deleted: `src/triangle.rs` - `a_ray_hits_the_triangle_with_barycentric_coordinates`: `Triangle::new(Vec3::new(-1.0, -1.0, -2.0), Vec3::new(1.0, -1.0, -2.0), Vec3::new(0.0, 1.0, -2.0))`; ray `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0))`; assert `t == 2.0`, `normal == Vec3::new(0.0, 0.0, 1.0)`, `front_face`, `u == 0.25`, `v == 0.5` (within `1e-9`).
- New/changed/deleted: `src/main.rs` - `tests::the_triangle_is_rendered_above_the_sphere`: `let pixels = render(WIDTH, HEIGHT); let triangle = pixels[10 * WIDTH + 100];` assert `(triangle.x - 0.5).abs() < 1e-9`, `(triangle.y - 0.5).abs() < 1e-9` and `(triangle.z - 1.0).abs() < 1e-9`. That pixel's ray meets the triangle's `(0, 0, 1)` normal at `z = -2` and misses the sphere, so its colour is `(0.5, 0.5, 1.0)`.
- Deleted tests: none. Existing sphere and render tests stay and must still pass.
- Fast gate: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image, because the render loop's scene and a new material-free shape changed. Run `cargo run --release > /tmp/opencode/render.ppm` (the command-line phase has not landed yet) and check the PPM opens and contains the triangle.
- Slow gate: none.

**Acceptance test:**
- **Executor:** agent.
- Run `cargo run --release > /tmp/opencode/render.ppm`; confirm the file starts with `P3`, `200 100`, `255` and `file /tmp/opencode/render.ppm` reports a Netpbm image.
- Confirm the triangle is visible: `grep -c '^127 127 255$' /tmp/opencode/render.ppm` is greater than zero (the triangle's `(0.5, 0.5, 1.0)` normal colour), and read or view the image to see the triangle in the upper centre above the sphere.
- Done when the rendered scene shows the triangle above the sphere and the fast gate passes.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Plane` and `Triangle` build every hit through `HitRecord::new`, normalize their outward normal, and fill `(u, v)` in `0..=1`.
- [ ] `scene()` contains exactly the two spheres and the one triangle; `ray_colour`, `Camera`, `render`, `HittableList` and the output are unchanged.
- [ ] `Vec3::cross` is used by `Triangle` with no dead-code allowance and no plan-naming comment left in `src/`.
- [ ] Named tests pass; test budget respected (three new functions, none deleted; receipt reports functions added/deleted).
- [ ] Fast phase gate and the rendered-image conditional gate from `AGENT-INSTRUCTIONS/LOCAL/gates.md` pass.
- [ ] `Cargo.toml` still has no dependency; no `unsafe`.
- [ ] No `docs/` page is stale: `docs/requirements.md` already states plane/triangle coordinates and geometry, so no page changes.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists; acceptance test has passing evidence.
- [ ] On passing evidence: compress this file into `phases/done/B2-planes-and-triangles.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.
- [ ] Promote B3 and detail it, or leave the plan ready for the next phase.

**Exit:** the scene renders a visible triangle above the sphere, and `Plane` and `Triangle` are tested hit shapes with face side and texture coordinates; gates green.
