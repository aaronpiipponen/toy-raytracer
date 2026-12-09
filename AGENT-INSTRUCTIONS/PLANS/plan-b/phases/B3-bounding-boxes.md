## Phase B3 - Bounding boxes

**Status:** active.
**Depends on:** B2 (`Plane`, `Triangle`, `Sphere` and `HittableList` all implement `Hittable`; `Plane` is not in the scene).
**Scope:** add `src/aabb.rs` with an `Aabb` type and its ray-overlap test, add `bounding_box(&self) -> Option<Aabb>` to `Hittable`, implement it for every `Hittable` type (a box for `Sphere` and `Triangle`, `None` for `Plane` and `HittableList`), and make `HittableList::hit` test each object's box before calling its `hit`. Register the module in `src/main.rs`. No scene change, no material, no output, no command-line change, no image change.
**Gate level:** standard - the render loop now passes through a new culling predicate and the rendered image must stay byte-identical; no data, credential or cross-package seam is touched.
**Simplicity statement:** the box test is a flat slab test over three axes with no epsilon fudging beyond the existing `t_min`/`t_max` bounds. The phase does not add a bounding-volume hierarchy, does not merge child boxes into a `HittableList` box (the list reports `None` and is always tested), does not shrink boxes, does not add a box to `Plane`, and does not handle a box test as an error case: a ray with a zero direction component yields infinite slab bounds through ordinary `f64` arithmetic, and a ray whose origin lies on a slab boundary while its direction component is zero is inside that slab, which the `f64::max`/`f64::min` calls treat as non-rejecting. No legacy or defensive code is added or deleted.

**Current state (verified):**
- `src/hittable.rs:43-46` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }`.
- `src/hittable.rs:60-71` - `impl Hittable for HittableList` loops over `&self.objects`, sets `let limit = nearest.map_or(t_max, |hit| hit.t)`, and calls `object.hit(ray, t_min, limit)`.
- `src/sphere.rs:19` - `impl Hittable for Sphere`; the shape holds `pub center: Vec3` and `pub radius: f64`.
- `src/plane.rs:23` - `impl Hittable for Plane`; an infinite plane, so it has no box.
- `src/triangle.rs:21` - `impl Hittable for Triangle`; the shape holds `pub v0: Vec3`, `pub v1: Vec3` and `pub v2: Vec3`.
- `src/vec3.rs:5-10` - `#[derive(Clone, Copy, Debug, PartialEq)] pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }`; `Add`, `Sub` and `Mul<f64>` exist.
- `src/ray.rs:5-9` - `pub struct Ray { pub origin: Vec3, pub direction: Vec3 }`; `direction` is not normalised.
- `src/main.rs:3-13` - module list `mod camera; mod hittable; #[allow(dead_code)] mod plane; mod ray; #[allow(dead_code)] mod rng; mod sphere; mod triangle; mod vec3;`; no `aabb` module exists.
- `docs/requirements.md:29-30` - item 10 is the target behavior: every object reports an axis-aligned bounding box, the scene list tests a box before the object, and an infinite plane has no box and is always tested.

**Read first (do not invent):**
- `src/hittable.rs` - whole file; the trait, `HittableList::hit`, and `HitRecord`.
- `src/sphere.rs`, `src/triangle.rs`, `src/plane.rs` - each `impl Hittable` block; every impl gains one method.
- `src/ray.rs` and `src/vec3.rs` - `Ray` fields and the `Vec3` operators the box math uses.
- `src/main.rs` - the module list only.
- `docs/requirements.md` items 9 and 10 - the geometry target behavior.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate.

**Build plan:**
0. Before the first code edit, render the current image to `/tmp/opencode/render-b3-before.ppm` with `cargo run --release > /tmp/opencode/render-b3-before.ppm`. The phase changes no scene value, so the final image must match this file byte for byte.

1. `src/aabb.rs` - create the module with this shape (fill the body exactly as shown):

   ```rust
   //! Axis-aligned bounding boxes.

   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// An axis-aligned box from `min` to `max`.
   #[derive(Clone, Copy, Debug, PartialEq)]
   pub struct Aabb {
       pub min: Vec3,
       pub max: Vec3,
   }

   impl Aabb {
       /// A box spanning `min` to `max` on each axis.
       pub fn new(min: Vec3, max: Vec3) -> Self {
           Aabb { min, max }
       }

       /// Whether the ray overlaps the box between `t_min` and `t_max`.
       pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
           let origin = [ray.origin.x, ray.origin.y, ray.origin.z];
           let direction = [ray.direction.x, ray.direction.y, ray.direction.z];
           let min = [self.min.x, self.min.y, self.min.z];
           let max = [self.max.x, self.max.y, self.max.z];
           let mut closest = t_min;
           let mut farthest = t_max;
           for axis in 0..3 {
               let inverse = 1.0 / direction[axis];
               let mut near = (min[axis] - origin[axis]) * inverse;
               let mut far = (max[axis] - origin[axis]) * inverse;
               if near > far {
                   std::mem::swap(&mut near, &mut far);
               }
               closest = closest.max(near);
               farthest = farthest.min(far);
               if closest > farthest {
                   return false;
               }
           }
           true
       }
   }
   ```

   `f64::max` and `f64::min` return the non-NaN operand, so a zero direction component whose origin sits on a slab boundary leaves that axis non-rejecting. A zero direction component whose origin is outside the slab produces matching infinite near and far values, which rejects the box.

2. `src/hittable.rs` - add `use crate::aabb::Aabb;` as the first import, before `use crate::ray::Ray;`, so rustfmt's import ordering holds, and extend the trait:

   ```rust
   pub trait Hittable {
       /// The nearest hit with `t` in `t_min..t_max`, if any.
       fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;

       /// The axis-aligned box around the object, or `None` when it has no finite box.
       fn bounding_box(&self) -> Option<Aabb>;
   }
   ```

   In `impl Hittable for HittableList`, add:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       None
   }
   ```

   and make the loop test the box before the object:

   ```rust
   for object in &self.objects {
       let limit = nearest.map_or(t_max, |hit| hit.t);
       if let Some(bounds) = object.bounding_box() {
           if !bounds.hit(ray, t_min, limit) {
               continue;
           }
       }
       if let Some(hit) = object.hit(ray, t_min, limit) {
           nearest = Some(hit);
       }
   }
   ```

   The list reports `None` because a scene list is a collection, not a scene object; a nested list is always tested. Passing `limit` keeps the existing pruning by the nearest hit.

3. `src/sphere.rs` - add `use crate::aabb::Aabb;` as the first import, before `use crate::hittable::{HitRecord, Hittable};`, and, inside `impl Hittable for Sphere` after `hit`:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       let radius = Vec3::new(self.radius, self.radius, self.radius);
       Some(Aabb::new(self.center - radius, self.center + radius))
   }
   ```

4. `src/triangle.rs` - add `use crate::aabb::Aabb;` as the first import, before `use crate::hittable::{HitRecord, Hittable};`, and, inside `impl Hittable for Triangle` after `hit`:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       let min = Vec3::new(
           self.v0.x.min(self.v1.x).min(self.v2.x),
           self.v0.y.min(self.v1.y).min(self.v2.y),
           self.v0.z.min(self.v1.z).min(self.v2.z),
       );
       let max = Vec3::new(
           self.v0.x.max(self.v1.x).max(self.v2.x),
           self.v0.y.max(self.v1.y).max(self.v2.y),
           self.v0.z.max(self.v1.z).max(self.v2.z),
       );
       Some(Aabb::new(min, max))
   }
   ```

5. `src/plane.rs` - add `use crate::aabb::Aabb;` as the first import, before `use crate::hittable::{HitRecord, Hittable};`, and, inside `impl Hittable for Plane` after `hit`:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       None
   }
   ```

6. `src/main.rs` - add `mod aabb;` as the first module declaration, before `mod camera;`. Change nothing else: `scene()`, `render`, `ray_colour` and the output keep their current text.

7. Tests per the `Tests` section.

8. `docs/` - no page changes. `docs/requirements.md` item 10 already states the target behavior and stays accurate; `README.md` does not list modules or shapes, so it stays accurate.

**Callers / wiring to update:**
- `src/hittable.rs` - the trait gains `bounding_box`; `HittableList` implements it and tests each object's box.
- `src/sphere.rs`, `src/plane.rs`, `src/triangle.rs` - each existing `impl Hittable` gains `bounding_box`.
- `src/main.rs` - declare `mod aabb;`; no import is needed there because `main.rs` never names `Aabb`.
- `src/aabb.rs` - new module used by `hittable.rs`, `sphere.rs`, `triangle.rs` and `plane.rs`.
- `HittableList::hit` callers - none change; its signature is unchanged.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; `Aabb` is an in-memory value.

**Touched files:**
<!-- touched-files:start -->
- `src/aabb.rs` - created: `Aabb` with `new` and its slab-based ray-overlap `hit`
- `src/hittable.rs` - changed: trait gains `bounding_box`, `HittableList` returns `None` and tests boxes before objects
- `src/sphere.rs` - changed: `bounding_box` from center and radius
- `src/triangle.rs` - changed: `bounding_box` from the vertices' component-wise min and max
- `src/plane.rs` - changed: `bounding_box` returns `None`
- `src/main.rs` - changed: declares `mod aabb;`
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add any dependency to `Cargo.toml` and do not use `unsafe` (domain invariants 1 and 3).
- Do not change `HitRecord`, `HitRecord::new`, any shape's `hit`, `ray_colour`, `render`, `scene()`, the camera, the output format or the command line; the rendered image stays byte-identical.
- Do not add a bounding-volume hierarchy, a node tree, a second box test, or a cached box; one `Aabb` and one `HittableList::hit` path.
- Do not compute a box for `HittableList` or for `Plane`; both return `None`, and `Plane` stays out of the scene.
- Do not add `#[allow(dead_code)]` to `aabb`, `Aabb` or `bounding_box`: every item and field is read by the box test or a shape.
- Do not clamp, pad or round box bounds, and do not use an epsilon other than the existing `t_min`/`t_max` values.
- Do not add plan or phase references in code comments, and do not touch `docs/`, `README.md`, `Cargo.toml` or another plan's files.

**Tests:**
- New (3 functions, the phase maximum):
  - `src/aabb.rs` `mod tests` - `the_box_test_accepts_a_crossing_ray_and_rejects_a_missing_ray`: `Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0))` with ray `Ray::new(Vec3::new(0.0, 0.0, 3.0), Vec3::new(0.0, 0.0, -1.0))` hits (`true`), and ray `Ray::new(Vec3::new(2.0, 0.0, 3.0), Vec3::new(0.0, 0.0, -1.0))` misses (`false`), both with `t_min` `0.001` and `t_max` `f64::INFINITY`.
  - `src/sphere.rs` `mod tests` - `a_sphere_reports_the_box_around_it`: `Sphere::new(Vec3::new(0.0, 0.0, -2.0), 0.5)` reports `Some(Aabb::new(Vec3::new(-0.5, -0.5, -2.5), Vec3::new(0.5, 0.5, -1.5)))`.
  - `src/triangle.rs` `mod tests` - `a_triangle_reports_the_box_around_its_vertices`: `Triangle::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 0.0, -1.0), Vec3::new(0.0, 1.0, -1.0))` reports `Some(Aabb::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 1.0, -1.0)))`.
- Changed (1 function): `src/plane.rs` - `a_ray_parallel_to_the_plane_misses` gains `assert!(plane.bounding_box().is_none());` so the infinite plane's "no box" contract is proven without a fourth test function.
- Deleted: none.
- Fast gate: `cargo test` (all named tests), then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image is required because `HittableList::hit` now culls through a box and the image must stay byte-identical; see `Acceptance test`. Agent-generation gate: none.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
1. Render the final image: `cargo run --release > /tmp/opencode/render-b3-after.ppm` exits 0.
2. `cmp /tmp/opencode/render-b3-before.ppm /tmp/opencode/render-b3-after.ppm` exits 0 with no output, so the image is byte-identical to the pre-phase render.
3. `cargo test` keeps `the_center_pixel_shows_the_sphere_facing_the_camera` and `the_top_row_is_sky` green and the shape hit tests unchanged.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/aabb.rs` exists with `Aabb`, `new` and the slab-based `hit`.
- [ ] `Hittable` declares `bounding_box(&self) -> Option<Aabb>`; `Sphere` and `Triangle` return a box covering their geometry, `Plane` and `HittableList` return `None`.
- [ ] `HittableList::hit` tests each object's box against `t_min..limit` before calling `hit`, and a missing box means the object is tested.
- [ ] `src/main.rs` declares `mod aabb;`; `scene()`, the shapes' `hit` methods and the output are unchanged.
- [ ] The rendered image is byte-identical to the pre-phase render (`cmp` passes).
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added, 1 changed, 0 deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image check from `AGENT-INSTRUCTIONS/LOCAL/gates.md` pass; no slow gate applies.
- [ ] No `docs/` page needed a change; `docs/requirements.md` item 10 is accurate and no page refers to a plan.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists; no separate user test was required.
- [ ] On passing evidence: compress this file into `phases/done/B3-bounding-boxes.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: the next row is the closing survey, so report it rather than detail another phase.

**Exit:** every scene object reports its box or `None`, the scene list skips objects whose box the ray misses, and the rendered image is byte-identical to the image before the phase.
