## Phase B2 - Planes and triangles

**Status:** active.
**Depends on:** B1 (done): `HitRecord` carries `front_face`, `u`, `v` and `HitRecord::new` is the one constructor.
**Scope:** add `src/plane.rs` and `src/triangle.rs`, register both modules in `src/main.rs`, and add one triangle to the fixed scene. A plane reports (u, v) from the hit position along two in-plane axes modulo 1; a triangle reports barycentric (u, v). No bounding boxes, no materials, no output or command-line change.
**Gate level:** standard - two new self-contained shape modules and one scene addition with a changed rendered image; no data, credential or cross-package seam is touched.
**Simplicity statement:** the phase handles only a plane with a nonzero normal and a triangle with nonzero area. A ray parallel to a plane or triangle returns no hit, and a zero-area triangle returns no hit. It does not clip polygons, add epsilon tolerances, cull back faces beyond the normal rule, add a plane to the fixed scene, or handle materials, bounding boxes, the camera or the output. No legacy or defensive code is added or deleted.

**Current state (verified):**
- `src/hittable.rs:9-21` - `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub front_face: bool, pub u: f64, pub v: f64 }`; `normal` always points against the ray.
- `src/hittable.rs:23-41` - `impl HitRecord { pub fn new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64) -> Self }`; the one constructor of a record.
- `src/hittable.rs:60-70` - `HittableList::hit` tests `Box<dyn Hittable>` values and keeps the nearest; it accepts any new `Hittable` impl.
- `src/sphere.rs:20-46` - `impl Hittable for Sphere` is the pattern a shape module follows: `hit` returns an `Option<HitRecord>` built through `HitRecord::new`, and `#[cfg(test)] mod tests` sits below it.
- `src/main.rs:3-10` - the module list; `mod rng;` carries `#[allow(dead_code)]` and the comment `// Seeded randomness for the scattering and sampling the plans add.` (reworded by this phase).
- `src/main.rs:23-30` - `ray_colour` uses `hit.normal`, so a new shape takes part in normal colouring with no edit.
- `src/main.rs:32-37` - `scene()` adds a sphere at `(0.0, 0.0, -1.0)` with radius `0.5` and a sphere at `(0.0, -100.5, -1.0)` with radius `100.0`.
- `src/main.rs:82-97` - `mod tests`; `WIDTH` is 200, `HEIGHT` is 100, and the render loop maps column `c` to `u = c / 199` and output row `r` to `v = (99 - r) / 99`, both from the lower left.
- `src/vec3.rs:17-29` - `Vec3::dot`, and `Vec3::cross` currently carrying `#[allow(dead_code)]` and the comment `// For the triangle normals the geometry plan adds.` (both removed by this phase).
- `src/vec3.rs:31-38,75-80` - `Vec3::length`, `Vec3::unit` and `Div<f64>`, which `Plane` and `Triangle` use.
- `src/ray.rs:11-18` - `Ray::new` and `Ray::at`.
- `src/plane.rs`, `src/triangle.rs` - do not exist yet.
- `docs/requirements.md:23-30` - items 8 and 9 already state plane and triangle texture coordinates and the two shapes; nothing in that file becomes wrong.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - the repository map lists the `src/` modules and does not name the two new files (updated by this phase).

**Read first (do not invent):**
- `src/hittable.rs` - whole file; `HitRecord`, `HitRecord::new` and the `Hittable` trait are the contract both new shapes use.
- `src/sphere.rs` - whole file; both new modules follow its `hit` shape and test layout.
- `src/vec3.rs` - `dot`, `cross`, `unit`, `Sub`, `Mul<f64>`, `Div<f64>`, and `f64::rem_euclid`.
- `src/ray.rs` - the ray fields and `at`.
- `src/main.rs` - the module list, `scene`, `render`, `WIDTH`, `HEIGHT` and the tests.
- `src/camera.rs` - the viewport is `x` in `-2..=2` and `y` in `-1..=1` at `z = -1` for the 2:1 image.
- `docs/requirements.md` - items 8 and 9 are the target behaviour.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate commands.

**Build plan:**
1. Create `src/plane.rs` with this content:

   ```rust
   //! Infinite planes.

   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// An infinite plane through `point` whose unit normal points along `normal`.
   pub struct Plane {
       pub point: Vec3,
       pub normal: Vec3,
   }

   impl Plane {
       /// An infinite plane through `point` with the direction of `normal`, stored normalized.
       pub fn new(point: Vec3, normal: Vec3) -> Self {
           Plane {
               point,
               normal: normal.unit(),
           }
       }
   }

   impl Hittable for Plane {
       fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
           let denominator = self.normal.dot(ray.direction);
           if denominator == 0.0 {
               return None;
           }
           let t = (self.point - ray.origin).dot(self.normal) / denominator;
           if t <= t_min || t >= t_max {
               return None;
           }
           let point = ray.at(t);
           let helper = if self.normal.x.abs() > 0.9 {
               Vec3::new(0.0, 1.0, 0.0)
           } else {
               Vec3::new(1.0, 0.0, 0.0)
           };
           let u_axis = self.normal.cross(helper).unit();
           let v_axis = self.normal.cross(u_axis);
           let offset = point - self.point;
           let u = offset.dot(u_axis).rem_euclid(1.0);
           let v = offset.dot(v_axis).rem_euclid(1.0);
           Some(HitRecord::new(ray, t, point, self.normal, u, v))
       }
   }
   ```

   `v_axis` needs no `unit()`: the stored normal and `u_axis` are unit length and perpendicular, so their cross product is unit length. The helper axis avoids a zero cross product when the normal points along `x`.

2. Create `src/triangle.rs` with this content:

   ```rust
   //! Triangles.

   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// A triangle with vertices `a`, `b` and `c`.
   pub struct Triangle {
       pub a: Vec3,
       pub b: Vec3,
       pub c: Vec3,
   }

   impl Triangle {
       /// A triangle with vertices `a`, `b` and `c`.
       pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Self {
           Triangle { a, b, c }
       }
   }

   impl Hittable for Triangle {
       fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
           let edge1 = self.b - self.a;
           let edge2 = self.c - self.a;
           let h = ray.direction.cross(edge2);
           let determinant = edge1.dot(h);
           if determinant == 0.0 {
               return None;
           }
           let inverse = 1.0 / determinant;
           let s = ray.origin - self.a;
           let u = s.dot(h) * inverse;
           if u < 0.0 || u > 1.0 {
               return None;
           }
           let q = s.cross(edge1);
           let v = ray.direction.dot(q) * inverse;
           if v < 0.0 || u + v > 1.0 {
               return None;
           }
           let t = edge2.dot(q) * inverse;
           if t <= t_min || t >= t_max {
               return None;
           }
           let point = ray.at(t);
           let outward_normal = edge1.cross(edge2).unit();
           Some(HitRecord::new(ray, t, point, outward_normal, u, v))
       }
   }
   ```

   `u` and `v` are the barycentric weights of `b` and `c`, so the weight of `a` is `1 - u - v`. The face side and the ray-facing normal come from `HitRecord::new`; this shape does not build a record itself.

3. `src/main.rs`, module list - add the two modules and reword the `rng` comment:

   ```rust
   // before
   // Seeded randomness for the scattering and sampling the plans add.
   #[allow(dead_code)]
   mod rng;
   mod sphere;
   mod vec3;

   // after
   // Seeded randomness for scattering and sampling.
   #[allow(dead_code)]
   mod rng;
   // The fixed scene has no plane.
   #[allow(dead_code)]
   mod plane;
   mod sphere;
   mod triangle;
   mod vec3;
   ```

   `plane` is tested but not used by the fixed scene, so it carries `#[allow(dead_code)]` exactly as `rng` does.

4. `src/main.rs`, imports - add `use triangle::Triangle;` beside the existing `use sphere::Sphere;` (line 17). Do not import `Plane`.

5. `src/main.rs`, `scene()` - add the triangle as the third object so the upper right of the image shows it:

   ```rust
   fn scene() -> HittableList {
       let mut world = HittableList::default();
       world.add(Box::new(Sphere::new(Vec3::new(0.0, 0.0, -1.0), 0.5)));
       world.add(Box::new(Sphere::new(Vec3::new(0.0, -100.5, -1.0), 100.0)));
       world.add(Box::new(Triangle::new(
           Vec3::new(0.8, 0.0, -1.0),
           Vec3::new(2.0, 0.0, -1.0),
           Vec3::new(0.8, 1.4, -1.0),
       )));
       world
   }
   ```

   The triangle lies in the `z = -1` plane, right of the unit sphere's silhouette and above the large ground sphere, so only sky pixels change. Its outward normal is `(0, 0, 1)`.

6. `src/vec3.rs:21-22` - remove the `// For the triangle normals the geometry plan adds.` comment and the `#[allow(dead_code)]` line above `pub fn cross`, because `triangle.rs` now calls `cross`.

7. `src/plane.rs`, `src/triangle.rs` and `src/main.rs` - add the tests named in `Tests` below.

8. `AGENT-INSTRUCTIONS/LOCAL/project.md` - in the repository map line, replace the fragment `material.rs (the Material trait and the diffuse, metal and glass materials), sphere.rs` with `material.rs (the Material trait and the diffuse, metal and glass materials), plane.rs (an infinite plane), triangle.rs (a triangle), sphere.rs`. Load the `agent-instructions` skill before this held edit. Change nothing else in the file.

9. `docs/` - no page changes. `docs/requirements.md` items 8 and 9 already state the plane and triangle behaviour, and neither the product overview nor the repository map's other entries becomes wrong.

**Callers / wiring to update:**
- `src/main.rs:3-10` - module declarations for `plane` and `triangle`.
- `src/main.rs:17` - `use triangle::Triangle;`.
- `src/main.rs:32-37` - `scene()` gains the triangle.
- `src/hittable.rs:60-70` - no edit; `HittableList` already accepts both shapes through `Box<dyn Hittable>`.
- No other file reads or builds `HitRecord` (verified by grep across `src/`).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; `HitRecord` is an in-memory value.

**Touched files:**
<!-- touched-files:start -->
- `src/plane.rs` - created: `Plane` with the point/normal hit, texture coordinates modulo 1, and its unit test
- `src/triangle.rs` - created: `Triangle` with the Möller-Trumbore hit, barycentric texture coordinates, and its unit test
- `src/main.rs` - changed: register both modules, import `Triangle`, add the triangle to `scene()`, add a render test, reword the `rng` comment
- `src/vec3.rs` - changed: remove the plan-referencing comment and `#[allow(dead_code)]` from `cross`
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: the repository map names `plane.rs` and `triangle.rs`
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add any dependency to `Cargo.toml` and do not use `unsafe` (domain invariants 1 and 3).
- Do not build a `HitRecord` by struct literal outside `HitRecord::new`, and do not change `HitRecord`, `HitRecord::new` or the `Hittable` trait.
- Do not clamp or wrap `u` and `v` beyond `rem_euclid(1.0)` on the plane and the barycentric values on the triangle.
- Do not add a plane to the fixed scene, change the two spheres, the camera, `render`, `ray_colour` or the output, and do not change the existing sphere or render tests.
- Do not add epsilon tolerances, polygon clipping, back-face culling or a second intersection path; a parallel ray or a zero-area triangle returns `None`.
- Do not touch `docs/`, `README.md`, `Cargo.toml` or another plan's files, and do not write plan or phase references in code comments.

**Tests:**
- New (3 functions):
  - `src/plane.rs` `mod tests`: `a_ray_hits_the_plane_with_texture_coordinates_modulo_one` - plane `Plane::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0))`, ray `Ray::new(Vec3::new(0.25, 0.5, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `Some` with `t` about `1.0`, `front_face` true, `normal == Vec3::new(0.0, 0.0, 1.0)`, `u` about `0.5` and `v` about `0.75` (the negative offset wraps to `0.75`), each within `1e-9`.
  - `src/triangle.rs` `mod tests`: `a_ray_hits_the_triangle_with_barycentric_coordinates` - triangle `Triangle::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 0.0, -1.0), Vec3::new(0.0, 1.0, -1.0))`, ray `Ray::new(Vec3::new(0.25, 0.25, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `Some` with `t` about `1.0`, `front_face` true, `normal == Vec3::new(0.0, 0.0, 1.0)`, and `u` and `v` about `0.25`, each within `1e-9`.
  - `src/main.rs` `mod tests`: `the_scene_renders_the_triangle_in_the_upper_right` - `let pixels = render(WIDTH, HEIGHT);` and assert `(pixels[30 * WIDTH + 180] - Vec3::new(0.5, 0.5, 1.0)).length() < 1e-9` with a message naming the pixel. Column 180, row 30 is inside the triangle and outside both spheres, and the triangle's normal colour is `(0.5, 0.5, 1.0)`.
- Changed: none. Deleted: none.
- Fast gate: `cargo test` (all named tests), then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image is required because the scene gains a shape and the image changes: run `cargo run --release > /tmp/opencode/render-b2.ppm`, open the image and confirm the triangle appears in the upper right with both spheres unchanged. Agent-generation gate: none.
- Slow gate (>2 minutes): none.

**User test (acceptance):**
- **Executor:** not required.
- Not required - automated phase gates prove acceptance: the plane and triangle tests prove the two hit rules and their (u, v), the render test proves the triangle is in the scene, and the rendered-image gate shows it in the output.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Plane` reports a hit with (u, v) in `0..1` modulo 1 along the two in-plane axes, and a parallel ray returns `None`.
- [ ] `Triangle` reports a Möller-Trumbore hit with barycentric `u` and `v`, and a zero-area or missed triangle returns `None`.
- [ ] Both shapes build records only through `HitRecord::new`, so `front_face` and the ray-facing normal follow B1's contract.
- [ ] `scene()` contains the triangle and the two existing spheres, and `src/main.rs` still renders the spheres unchanged.
- [ ] The B1 carry-over is done: `src/vec3.rs` `cross` has no plan comment and no `#[allow(dead_code)]`, and `src/main.rs` names no plan in the `rng` comment.
- [ ] `AGENT-INSTRUCTIONS/LOCAL/project.md` names `plane.rs` and `triangle.rs`; no `docs/` page is stale or wrong, and none refers to a plan.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added, 0 changed, 0 deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate from `AGENT-INSTRUCTIONS/LOCAL/gates.md` pass; no slow gate applies.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists; no separate user test was required.
- [ ] On passing evidence: compress this file into `done/B2-planes-and-triangles.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.

**Exit:** the scene holds planes and triangles, the rendered image shows a triangle in the upper right, planes and triangles record face side and (u, v), and all gates are green.
