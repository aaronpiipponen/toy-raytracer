## Phase B3 - Bounding boxes

**Status:** active.
**Depends on:** B2 (done, `phases/done/B2-planes-and-triangles.md`): `Plane` and `Triangle` implement `Hittable` through `HitRecord::new`, and `scene()` holds two spheres and one triangle.
**Scope:** one new module, `src/aabb.rs`, a `bounding_box` method on the `Hittable` trait with one implementation per shape and for `HittableList`, and a box test in `HittableList::hit` before each object's own test. No BVH, no scene change, no material, camera or output change.
**Gate level:** standard - a bounded addition behind the existing trait. The render must stay byte-identical, which the acceptance `cmp` proves directly.
**Simplicity statement:** boxes are computed on demand in `bounding_box` and are not stored on any shape. A triangle reports the exact componentwise min and max of its vertices, with no padding for its flat axis. The slab test therefore rejects only when the surviving interval is empty (`t_max < t_min`), so a flat box whose interval collapses to one `t` still passes to the object's own `hit`, which decides. A plane reports no box and is always tested by its own `hit`. An empty `HittableList` and a list holding a plane report no box. No BVH, no tree rebuild, no box cache and no epsilon beyond the slab comparison below.

**Current state (verified):**
- `src/hittable.rs:42-45` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }`. This phase adds the second method below.
- `src/hittable.rs:47-70` - `HittableList` holds `Vec<Box<dyn Hittable>>`, its `hit` shrinks `limit` to the nearest hit found so far, and it is the only caller of each object's `hit`.
- `src/sphere.rs:8-17` - `Sphere { center, radius }` with `Sphere::new`. `src/triangle.rs:7-17` - `Triangle { v0, v1, v2 }`. `src/plane.rs:7-16` - `Plane { point, normal }`.
- `src/vec3.rs:6-10` - `Vec3` fields `x`, `y`, `z` are public, and `Vec3` derives `PartialEq`. `src/ray.rs:16-18` - `Ray::at(t)`. `Ray.direction` is not normalised.
- `src/main.rs:3-13` - module declarations in alphabetical order. `docs/requirements.md` item 10 already states this behaviour.

**Read first (do not invent):**
- `src/hittable.rs` - whole file. The trait, `HitRecord::new` and the `HittableList::hit` loop.
- `src/sphere.rs`, `src/triangle.rs`, `src/plane.rs` - whole files. The fields each `bounding_box` reads.
- `src/vec3.rs` and `src/ray.rs` - whole files.
- `src/main.rs` - module list and `scene()`.
- `docs/requirements.md` item 10 and `AGENT-INSTRUCTIONS/LOCAL/gates.md`.

**Build plan:**

0. Before any edit, run `cargo run --release > /tmp/opencode/render-b3-before.ppm`. The acceptance test compares against this file.
1. Create `src/aabb.rs`:

   ```rust
   //! Axis-aligned bounding boxes.

   use crate::ray::Ray;
   use crate::vec3::Vec3;

   #[derive(Clone, Copy, Debug, PartialEq)]
   pub struct Aabb {
       pub min: Vec3,
       pub max: Vec3,
   }

   impl Aabb {
       pub fn new(min: Vec3, max: Vec3) -> Self {
           Aabb { min, max }
       }

       pub fn surrounding(a: Aabb, b: Aabb) -> Self {
           Aabb::new(
               Vec3::new(
                   a.min.x.min(b.min.x),
                   a.min.y.min(b.min.y),
                   a.min.z.min(b.min.z),
               ),
               Vec3::new(
                   a.max.x.max(b.max.x),
                   a.max.y.max(b.max.y),
                   a.max.z.max(b.max.z),
               ),
           )
       }

       pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
           let origin = [ray.origin.x, ray.origin.y, ray.origin.z];
           let direction = [ray.direction.x, ray.direction.y, ray.direction.z];
           let min = [self.min.x, self.min.y, self.min.z];
           let max = [self.max.x, self.max.y, self.max.z];
           let mut t_min = t_min;
           let mut t_max = t_max;
           for axis in 0..3 {
               if direction[axis] == 0.0 {
                   if origin[axis] < min[axis] || origin[axis] > max[axis] {
                       return false;
                   }
                   continue;
               }
               let inv = 1.0 / direction[axis];
               let mut t0 = (min[axis] - origin[axis]) * inv;
               let mut t1 = (max[axis] - origin[axis]) * inv;
               if inv < 0.0 {
                   std::mem::swap(&mut t0, &mut t1);
               }
               t_min = t_min.max(t0);
               t_max = t_max.min(t1);
               if t_max < t_min {
                   return false;
               }
           }
           true
       }
   }
   ```

   The zero-direction branch keeps an origin outside the slab on that axis a miss and an origin inside it unconstrained on that axis. It is the only special case in the slab test.

2. `src/hittable.rs` - add `use crate::aabb::Aabb;` beside the other `use` lines. Add the method to the trait:

   ```rust
   pub trait Hittable {
       fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
       fn bounding_box(&self) -> Option<Aabb>;
   }
   ```

   In `HittableList::hit`, after the `limit` line and before each `object.hit` call, add:

   ```rust
   if let Some(object_box) = object.bounding_box() {
       if !object_box.hit(ray, t_min, limit) {
           continue;
       }
   }
   ```

   Add the list implementation in its existing `impl Hittable for HittableList` block:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       let mut combined: Option<Aabb> = None;
       for object in &self.objects {
           let object_box = object.bounding_box()?;
           combined = Some(match combined {
               None => object_box,
               Some(box_) => Aabb::surrounding(box_, object_box),
           });
       }
       combined
   }
   ```

   An object with no box therefore makes the whole list unbounded, and an empty list reports `None`. `HittableList::bounding_box` and `Aabb::surrounding` exist because requirement 10 states that every object reports a box and the list is itself a `Hittable` used through the trait in `ray_colour`. Their reader is any trait-object caller asking for the scene list's box. No other code calls them in this phase.

3. `src/sphere.rs` - add the import `use crate::aabb::Aabb;` and this method in `impl Hittable for Sphere`:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       let offset = Vec3::new(self.radius, self.radius, self.radius);
       Some(Aabb::new(self.center - offset, self.center + offset))
   }
   ```

4. `src/triangle.rs` - add the import `use crate::aabb::Aabb;` and this method in `impl Hittable for Triangle`:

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

   No padding is added, including on a flat axis.

5. `src/plane.rs` - add the import `use crate::aabb::Aabb;` and this method in `impl Hittable for Plane`, which always returns `None` because the plane is infinite:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       None
   }
   ```

6. `src/main.rs` - add `mod aabb;` as the first module declaration, before `mod camera;`, keeping the alphabetical list. No other change there. `scene()`, `ray_colour` and `render` are untouched.

7. Tests, exactly the three named under Tests. Add `#[cfg(test)] mod tests` at the end of `src/aabb.rs` (with `use super::*;`, `use crate::hittable::Hittable;`, `use crate::plane::Plane;`, `use crate::sphere::Sphere;` and `use crate::triangle::Triangle;` inside it, since `bounding_box` is a trait method) and at the end of `src/hittable.rs` (with `use super::*;`, `use crate::plane::Plane;` and `use crate::sphere::Sphere;` inside it). Nothing else changes.

8. `AGENT-INSTRUCTIONS/LOCAL/project.md` - add `aabb.rs` (axis-aligned bounding boxes) to the `src/` repository-map list, after `hittable.rs`. No `docs/` page changes. `docs/requirements.md` item 10 already states this behaviour, and `README.md` names no modules.

**Callers / wiring to update:**
- `src/hittable.rs` `HittableList::hit` - the only caller of `bounding_box` in production, plus the recursive call inside `HittableList::bounding_box` itself.
- `src/main.rs` `scene()` - no edit. Its objects gain boxes through their trait implementations.
- Every `Hittable` implementation must gain `bounding_box`, or the build fails in `src/sphere.rs`, `src/triangle.rs`, `src/plane.rs` and `src/hittable.rs`. There are no others.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none. Boxes are computed on demand and not stored.

**Touched files:**
<!-- touched-files:start -->
- `src/aabb.rs` - created: `Aabb` with `new`, `surrounding` and the slab `hit` test, and two tests
- `src/hittable.rs` - changed: `bounding_box` on the trait, a box test before each object in `HittableList::hit`, the list `bounding_box`, and one test
- `src/sphere.rs` - changed: `Sphere::bounding_box` returns `Some` box from center minus and plus the radius on every axis
- `src/triangle.rs` - changed: `Triangle::bounding_box` returns `Some` box from the componentwise min and max of the vertices
- `src/plane.rs` - changed: `Plane::bounding_box` returns `None`
- `src/main.rs` - changed: `mod aabb;` declaration only
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: repository map lists `aabb.rs`
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add any dependency to `Cargo.toml` and do not use `unsafe` (domain invariants 1 and 3).
- Do not store a box on any shape, add a BVH or a scene graph, or cache boxes.
- Do not pad a triangle box, and do not invent a box for a plane. A plane reports `None` and `HittableList` always tests it.
- Do not change any `hit` signature, `HitRecord::new`, `scene()`, `ray_colour`, `render`, the camera or the output format. The rendered image must stay byte-identical.
- Do not add plan or phase references in code comments, and do not touch `docs/` or `README.md`.

**Tests:**
- New (3 functions):
  - `src/aabb.rs` `a_ray_through_the_box_hits_and_a_ray_beside_it_misses`: box `Aabb::new(Vec3::new(-0.5, -0.5, -2.5), Vec3::new(0.5, 0.5, -1.5))`; ray `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0))` asserts `hit(&ray, 0.001, f64::INFINITY)` is true, and ray `Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0))` asserts false. The same test also asserts the flat box `Aabb::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(1.0, 1.0, -2.0))` returns true for the first ray moved to origin `(0.25, 0.25, 0.0)`, which proves a zero-thickness axis passes to the object's own test instead of rejecting the triangle.
  - `src/aabb.rs` `each_shape_reports_its_bounding_box_and_the_plane_reports_none`: `Sphere::new(Vec3::new(1.0, 2.0, -2.0), 0.5).bounding_box()` equals `Some(Aabb::new(Vec3::new(0.5, 1.5, -2.5), Vec3::new(1.5, 2.5, -1.5)))`; `Triangle::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(1.0, 0.0, -2.0), Vec3::new(0.0, 1.0, -2.0)).bounding_box()` equals `Some(Aabb::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(1.0, 1.0, -2.0)))`; `Plane::new(Vec3::new(0.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0)).bounding_box()` is `None`. This test imports `Plane`, `Sphere` and `Triangle` from their modules.
  - `src/hittable.rs` `the_list_skips_a_box_the_ray_misses_and_always_tests_the_plane`: a `HittableList` holding `Sphere::new(Vec3::new(0.0, 0.0, -2.0), 0.5)` and `Plane::new(Vec3::new(0.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0))`. Ray `Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0))` hits the plane, assert `t` is about `3.0` within `1e-9` and `front_face` is true. Ray `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0))` hits the sphere, assert `t` is about `1.5` within `1e-9`. This test imports `Plane` and `Sphere` from their modules.
- Changed: none. Deleted: none.
- Fast gate: `cargo test`, then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: the rendered image, proved byte-identical by the acceptance `cmp` below. Agent-generation gate: none.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- Run `cargo run --release > /tmp/opencode/render-b3-after.ppm`, then `cmp /tmp/opencode/render-b3-before.ppm /tmp/opencode/render-b3-after.ppm`. Expected: `cmp` prints nothing and exits 0. The box test changes no hit, so the image stays byte-identical to the B2 image rendered in step 0 of the build plan.
- Not required beyond this: no user judgement is involved, the check is mechanical.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Aabb::hit` returns false for a ray outside any slab, including a zero direction component with the origin outside that slab, and true for a ray through the box within `t_min..t_max`.
- [ ] `Sphere::bounding_box` and `Triangle::bounding_box` return the exact boxes in step 3 and step 4. `Plane::bounding_box` returns `None`.
- [ ] `HittableList::bounding_box` returns `None` for an empty list or a list holding a plane, and the surrounding box otherwise.
- [ ] `HittableList::hit` tests each object's box against the current `limit` before the object, and always tests a plane.
- [ ] The rendered image is byte-identical to the step 0 render.
- [ ] Named tests pass; test budget respected (REPO-RULES §3a): receipt reports 3 functions added, 0 changed, 0 deleted.
- [ ] Fast phase gate and the rendered-image conditional gate pass; no slow gate applies.
- [ ] No `docs/` page needed a change; `docs/requirements.md` item 10 is accurate and the repository map lists `aabb.rs`.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists.
- [ ] On passing evidence: compress this file into `phases/done/B3-bounding-boxes.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.

**Exit:** every object reports a bounding box (none for a plane), the scene list tests a box before its object, and the rendered image is unchanged byte for byte.
