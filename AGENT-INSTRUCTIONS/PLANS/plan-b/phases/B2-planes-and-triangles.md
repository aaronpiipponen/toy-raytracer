## Phase B2 - Planes and triangles

**Status:** active.
**Depends on:** B1 (`HitRecord` carries `front_face`, `u`, `v`; `HitRecord::new` is the only constructor).
**Scope:** add `src/plane.rs` (a point and a normal, infinite, (u, v) from the hit position along two
in-plane axes modulo 1) and `src/triangle.rs` (three vertices, Möller-Trumbore, barycentric (u, v)).
Register both modules in `src/main.rs`, add one triangle to the scene, and make `Vec3::cross` a used
method again. No material, no bounding box, no plane in the scene, no output or command-line change.
**Gate level:** standard - two new shape modules on the existing `Hittable` seam plus one scene
entry; the render loop, materials and output format stay untouched. No data, credential or
cross-package seam is touched.
**Simplicity statement:** planes have a non-zero unit normal and an infinite extent, and triangles
are non-degenerate. The phase does not cull back faces, does not clip (u, v), does not add a second
way to build a `HitRecord`, does not handle a zero-length normal, a zero-area triangle or a parallel
ray beyond returning `None`, does not add a plane to the scene, and does not add bounding boxes,
materials or shadows. No legacy or defensive code is added or deleted beyond removing the unused
marker on `Vec3::cross`.

**Current state (verified):**
- `src/hittable.rs` - `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub front_face: bool, pub u: f64, pub v: f64 }` (three fields carry `#[allow(dead_code)]`); `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> }`; `HitRecord::new(ray, t, point, outward_normal, u, v)` sets the ray-facing normal, the face side and the texture coordinates and is the only constructor.
- `src/vec3.rs:21-29` - `pub fn cross(self, other: Vec3) -> Vec3` carries `// For the triangle normals the geometry plan adds.` and `#[allow(dead_code)]`; the marker and the plan-referencing comment are stale once this phase uses the method.
- `src/vec3.rs` - `dot`, `length`, `unit`, `rem_euclid` availability (`rem_euclid` is `f64`'s own method), and the `Add`, `Sub`, `Neg`, `Mul<f64>`, `Div<f64>` operators used below.
- `src/ray.rs` - `pub struct Ray { pub origin: Vec3, pub direction: Vec3 }`, `Ray::new`, `Ray::at(t)`. `direction` is not normalised.
- `src/sphere.rs` - the model for a shape module: `//!` header, `impl Hittable for Sphere`, a `#[cfg(test)] mod tests` with `use super::*;`, and `HitRecord::new(ray, t, point, outward_normal, u, v)`.
- `src/main.rs:1-11` - module declarations `mod camera; mod hittable; mod ray; #[allow(dead_code)] mod rng; mod sphere; mod vec3;`; `use sphere::Sphere;`.
- `src/main.rs:32-37` - `scene()` adds two `Sphere`s; `use` and `scene()` are the wiring points this phase changes.
- `src/main.rs` - `render` is private, `WIDTH = 200`, `HEIGHT = 100`; `main` writes one `P3` PPM line per pixel: line 1 is `P3`, line 2 the dimensions, line 3 `255`, and pixel at row `r` from the top and column `c` is 1-based line `4 + r * 200 + c`.
- `docs/requirements.md` item 9 - the target behavior this phase makes real ("the scene can hold infinite planes ... and triangles"); item 10 (bounding boxes) stays for B3.

**Read first (do not invent):**
- `src/hittable.rs` - whole file; `HitRecord` and `HitRecord::new` are the contract every shape calls.
- `src/vec3.rs` - whole file; `cross`, `dot`, `unit`, `rem_euclid`, and the operators.
- `src/ray.rs` - whole file; `Ray::at` builds the hit point.
- `src/sphere.rs` - whole file; the shape-module shape and `HitRecord::new` usage.
- `src/main.rs` - the module list, imports, `scene()` and `render`'s PPM line order.
- `docs/requirements.md` items 7 to 9 - the geometry target behavior.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate.

**Build plan:**
1. `src/plane.rs` - create the module with this shape (fill the two bodies exactly as shown):

   ```rust
   //! Infinite planes.

   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// A point on a plane and the plane's unit normal.
   pub struct Plane {
       pub point: Vec3,
       pub normal: Vec3,
   }

   impl Plane {
       /// A plane through `point` with `normal` stored as a unit vector.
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
           if denominator.abs() < 1e-8 {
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
           let v_axis = self.normal.cross(u_axis).unit();
           let u = point.dot(u_axis).rem_euclid(1.0);
           let v = point.dot(v_axis).rem_euclid(1.0);
           Some(HitRecord::new(ray, t, point, self.normal, u, v))
       }
   }
   ```

   The helper choice keeps `cross` away from parallel vectors: `normal.x.abs() > 0.9` uses the y
   axis, otherwise the x axis. `rem_euclid(1.0)` places (u, v) in 0..=1 as requirement 8 asks.

2. `src/triangle.rs` - create the module with this shape (fill the body exactly as shown):

   ```rust
   //! Triangles.

   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// A triangle from three vertices, counter-clockwise seen from its front.
   pub struct Triangle {
       pub v0: Vec3,
       pub v1: Vec3,
       pub v2: Vec3,
   }

   impl Triangle {
       pub fn new(v0: Vec3, v1: Vec3, v2: Vec3) -> Self {
           Triangle { v0, v1, v2 }
       }
   }

   impl Hittable for Triangle {
       fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
           let edge1 = self.v1 - self.v0;
           let edge2 = self.v2 - self.v0;
           let h = ray.direction.cross(edge2);
           let a = edge1.dot(h);
           if a.abs() < 1e-8 {
               return None;
           }
           let f = 1.0 / a;
           let s = ray.origin - self.v0;
           let u = f * s.dot(h);
           if !(0.0..=1.0).contains(&u) {
               return None;
           }
           let q = s.cross(edge1);
           let v = f * ray.direction.dot(q);
           if v < 0.0 || u + v > 1.0 {
               return None;
           }
           let t = f * edge2.dot(q);
           if t <= t_min || t >= t_max {
               return None;
           }
           let outward_normal = edge1.cross(edge2).unit();
           Some(HitRecord::new(ray, t, ray.at(t), outward_normal, u, v))
       }
   }
   ```

   The returned `u` and `v` are the Möller-Trumbore barycentric weights of `v1` and `v2`; a
   back-face hit still returns them and `HitRecord::new` records the face side.

3. `src/vec3.rs` - remove the `#[allow(dead_code)]` attribute and the `// For the triangle normals the
   geometry plan adds.` comment above `pub fn cross`; keep the method body unchanged. `cross` is now
   used by both new modules.

4. `src/main.rs` - wiring:
   - add `mod plane;` between `mod hittable;` and `mod ray;`, with `#[allow(dead_code)]` on the line above it, because no scene entry constructs a `Plane` in this phase and the module is compiled only for its tests. Keep `mod triangle;` between `mod sphere;` and `mod vec3;`.
   - add `use triangle::Triangle;` next to `use sphere::Sphere;`.
   - append one triangle to `scene()` after the two spheres:

     ```rust
     world.add(Box::new(Triangle::new(
         Vec3::new(1.0, 0.0, -2.0),
         Vec3::new(2.0, 0.0, -2.0),
         Vec3::new(1.5, 0.8, -2.0),
     )));
     ```

     The triangle sits to the right of the sphere and above the large ground sphere, so it is not
     occluded in the rendered image. Its front normal is `(0, 0, 1)`, which the normal-colouring in
     `ray_colour` turns into the byte colour `127 127 255`.

5. `docs/` - no page changes. `docs/requirements.md` item 9 already states the target behavior and
   stays accurate; `README.md` describes the program without listing modules, so it stays accurate.

**Callers / wiring to update:**
- `src/main.rs` module list and `use` block - add both modules and the `Triangle` import (step 4).
- `src/main.rs` `scene()` - add the single `Triangle` (step 4); `HittableList::hit` and `ray_colour`
  need no edit because they already work through `Box<dyn Hittable>` and `HitRecord`.
- `src/vec3.rs` - no caller changes; only the stale marker and comment on `cross` are removed.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; `HitRecord` is an in-memory value, not a
  stored record.

**Touched files:**
<!-- touched-files:start -->
- `src/plane.rs` - created: `Plane` with `new` and its `Hittable` hit, (u, v) from two in-plane axes modulo 1
- `src/triangle.rs` - created: `Triangle` with `new` and its Möller-Trumbore `Hittable` hit, barycentric (u, v)
- `src/main.rs` - changed: declares `plane` and `triangle`, imports `Triangle`, adds one triangle to `scene()`
- `src/vec3.rs` - changed: `cross` loses its stale `#[allow(dead_code)]` and plan-referencing comment
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add any dependency to `Cargo.toml` and do not use `unsafe` (domain invariants 1 and 3).
- Do not add a second way to build a `HitRecord`: both shapes call `HitRecord::new`, and no struct
  literal or `set_face_normal` method is added.
- Do not change `HitRecord`, its `new` function, the `Hittable` trait, `HittableList`, `ray_colour`,
  `render`, the camera, the two spheres or the output format; the only scene change is the added
  triangle.
- Do not cull back faces, add a `bounding_box` method, or add a plane to `scene()`.
- Do not clamp or wrap (u, v) beyond `rem_euclid(1.0)` for the plane and the raw Möller-Trumbore
  weights for the triangle.
- Do not add plan or phase references in code comments, and do not touch `docs/`, `README.md`,
  `Cargo.toml` or another plan's files.

**Tests:**
- New (3 functions, the phase maximum):
  - `src/plane.rs` `mod tests` - `a_ray_hits_the_plane_from_the_front`: `Plane::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0))`, ray `Ray::new(Vec3::new(1.3, 2.25, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `Some`, `t` is about `1.0`, `point` is about `(1.3, 2.25, -1.0)`, `front_face` is `true`, `normal == Vec3::new(0.0, 0.0, 1.0)`, `u` is about `0.25` and `v` is about `0.7`, each within `1e-9`.
  - `src/plane.rs` `mod tests` - `a_ray_parallel_to_the_plane_misses`: the same plane, ray `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0))`; `hit` returns `None`.
  - `src/triangle.rs` `mod tests` - `a_ray_hits_the_triangle_and_records_barycentric_coordinates`: `Triangle::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 0.0, -1.0), Vec3::new(0.0, 1.0, -1.0))`, ray `Ray::new(Vec3::new(0.25, 0.25, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `Some` with `t` about `1.0`, `point` about `(0.25, 0.25, -1.0)`, `front_face` is `true`, `normal == Vec3::new(0.0, 0.0, 1.0)`, `u` about `0.25` and `v` about `0.25`, each within `1e-9`.
- Changed: none. Deleted: none.
- Fast gate: `cargo test` (all named tests), then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image is required because the scene gains a triangle and the image changes; see `Acceptance test` for the exact check. Agent-generation gate: none.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- Render the fixed 200 by 100 image and read two pixels:
  1. `cargo run --release > /tmp/opencode/render-b2.ppm` exits 0.
  2. `sed -n '8741p' /tmp/opencode/render-b2.ppm` prints `127 127 255`. That line is row 43 from the top, column 137, a point inside the added triangle whose flat normal `(0, 0, 1)` colours to `((0,0,1) + (1,1,1)) * 0.5` and rounds to those bytes.
  3. `sed -n '4p' /tmp/opencode/render-b2.ppm` prints a sky pixel (its blue channel is `255` and its red and green channels differ from `127`), so the triangle is distinct from the background.
- `cargo test` keeps `the_center_pixel_shows_the_sphere_facing_the_camera` and `the_top_row_is_sky` green.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/plane.rs` exists with `Plane`, its `new` and its `Hittable` hit; a ray parallel to the plane returns `None`; (u, v) is in 0..=1 from two in-plane axes.
- [ ] `src/triangle.rs` exists with `Triangle`, its `new` and its Möller-Trumbore hit; (u, v) are the barycentric weights and a back-face hit is not culled.
- [ ] Both shapes build their record through `HitRecord::new`; no second constructor exists.
- [ ] `src/main.rs` declares both modules, imports `Triangle` and adds exactly one triangle to `scene()`; `Vec3::cross` no longer carries `#[allow(dead_code)]` or the plan-referencing comment.
- [ ] The rendered PPM shows the triangle: the acceptance pixel checks pass.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added, 0 changed, 0 deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate from `AGENT-INSTRUCTIONS/LOCAL/gates.md` pass; no slow gate applies.
- [ ] No `docs/` page needed a change; `docs/requirements.md` item 9 is accurate and no page refers to a plan.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists; no separate user test was required.
- [ ] On passing evidence: compress this file into `phases/done/B2-planes-and-triangles.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote B3 and detail it.

**Exit:** the scene holds an infinite-plane type and a triangle type, one triangle is visible in the
rendered image, and every gate is green.
