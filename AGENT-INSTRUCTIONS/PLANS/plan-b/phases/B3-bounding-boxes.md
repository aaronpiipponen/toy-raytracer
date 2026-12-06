## Phase B3 - Bounding boxes

**Status:** active.
**Depends on:** B2 (done): `Sphere`, `Plane` and `Triangle` implement `Hittable`, and `HittableList::hit` tests every object in turn.
**Scope:** add `src/aabb.rs` with an `Aabb` type and a ray-box intersection test, add `bounding_box(&self) -> Option<Aabb>` to the `Hittable` trait, return a box from `Sphere` and `Triangle`, return `None` from `Plane`, and make `HittableList::hit` skip an object whose box the ray misses. No scene, camera, output, material or plane change.
**Gate level:** standard - a bounded runtime change to the scene traversal with a byte-identical rendered image required; no data, credential or cross-package seam is touched.
**Simplicity statement:** the phase adds one box test and one method. It does not add a BVH, split large objects, cull a nested list, test the list's own box, or change any shape's hit rule. A plane reports no box and is always tested. No legacy or defensive code is added or deleted.

**Current state (verified):**
- `src/hittable.rs:9-21` - `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub front_face: bool, pub u: f64, pub v: f64 }`.
- `src/hittable.rs:43-46` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }`; it has no box method.
- `src/hittable.rs:48-58` - `pub struct HittableList { pub objects: Vec<Box<dyn Hittable>> }` and `HittableList::add`.
- `src/hittable.rs:60-71` - `impl Hittable for HittableList` computes `let limit = nearest.map_or(t_max, |hit| hit.t);` and calls `object.hit(ray, t_min, limit)` for every object with no box test.
- `src/sphere.rs:9-18` - `Sphere { pub center: Vec3, pub radius: f64 }` and `Sphere::new`.
- `src/sphere.rs:20-46` - `impl Hittable for Sphere`; it builds its record through `HitRecord::new`.
- `src/triangle.rs:5-17` - `Triangle { pub a: Vec3, pub b: Vec3, pub c: Vec3 }` and `Triangle::new`.
- `src/triangle.rs:19-45` - `impl Hittable for Triangle`; it builds its record through `HitRecord::new`.
- `src/plane.rs:5-20` - `Plane { pub point: Vec3, pub normal: Vec3 }` and `Plane::new`, which stores the normal normalized.
- `src/plane.rs:22-49` - `impl Hittable for Plane`; it builds its record through `HitRecord::new`.
- `src/main.rs:3-14` - the module list declares `camera`, `hittable`, `ray`, `rng`, `plane`, `sphere`, `triangle` and `vec3`; no `aabb` module exists.
- `src/main.rs:37-47` - `scene()` adds two spheres and the triangle.
- `src/main.rs:49-62` - `render()` builds the scene once and sends every camera ray through `ray_colour`, which calls `world.hit`.
- `src/vec3.rs:5-10` - `Vec3` has public `x`, `y` and `z` fields and derives `PartialEq`.
- `src/vec3.rs:17-35` - `dot`, `cross`, `length` and `unit`.
- `src/ray.rs:5-18` - `Ray { pub origin: Vec3, pub direction: Vec3 }`, `Ray::new` and `Ray::at`.
- `src/aabb.rs` - does not exist yet.
- `docs/requirements.md:29-30` - item 10 already states the box behavior and the plane exception, so no `docs/` page changes.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map lists the modules and does not name `aabb.rs` (updated by this phase).

**Read first (do not invent):**
- `src/hittable.rs` - whole file; `Hittable`, `HittableList` and the nearest-hit loop are the seam this phase changes.
- `src/sphere.rs` - whole file; it supplies the box and follows the existing `impl Hittable` shape.
- `src/triangle.rs` - whole file; it supplies the box from its three vertices.
- `src/plane.rs` - whole file; it is the shape with no box.
- `src/main.rs` - the module list, `scene`, `render` and the tests.
- `src/vec3.rs` - the public fields, `PartialEq`, `dot`, `cross` and the arithmetic traits.
- `src/ray.rs` - the ray fields.
- `docs/requirements.md` - item 10 is the target behavior.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate commands.

**Build plan:**
1. Before any edit, from the clean B2 head, save the baseline image: `cargo run --release > /tmp/opencode/render-b3-before.ppm`.
2. Create `src/aabb.rs` with this content:

   ```rust
   //! Axis-aligned bounding boxes.

   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// An axis-aligned box that spans `min` to `max` on each axis.
   #[derive(Clone, Copy, Debug, PartialEq)]
   pub struct Aabb {
       pub min: Vec3,
       pub max: Vec3,
   }

   impl Aabb {
       /// A box that spans `min` to `max` on each axis.
       pub fn new(min: Vec3, max: Vec3) -> Self {
           Aabb { min, max }
       }

       /// Whether the ray crosses the box with `t` in `t_min..t_max`.
       pub fn intersects(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
           let origins = [ray.origin.x, ray.origin.y, ray.origin.z];
           let directions = [ray.direction.x, ray.direction.y, ray.direction.z];
           let mins = [self.min.x, self.min.y, self.min.z];
           let maxs = [self.max.x, self.max.y, self.max.z];
           let mut near = t_min;
           let mut far = t_max;
           for axis in 0..3 {
               if directions[axis] == 0.0 {
                   if origins[axis] < mins[axis] || origins[axis] > maxs[axis] {
                       return false;
                   }
                   continue;
               }
               let inverse = 1.0 / directions[axis];
               let mut first = (mins[axis] - origins[axis]) * inverse;
               let mut second = (maxs[axis] - origins[axis]) * inverse;
               if first > second {
                   std::mem::swap(&mut first, &mut second);
               }
               near = near.max(first);
               far = far.min(second);
               if near >= far {
                   return false;
               }
           }
           true
       }
   }
   ```

   The zero-direction branch handles a ray parallel to a slab without producing a NaN from `0.0 * f64::INFINITY`. The interval stays open at both ends, matching the shapes' `t <= t_min || t >= t_max` rule.

3. `src/hittable.rs`, imports and trait - add `use crate::aabb::Aabb;` beside the existing `use crate::ray::Ray;`, and add the method to `Hittable`:

   ```rust
   pub trait Hittable {
       /// The nearest hit with `t` in `t_min..t_max`, if any.
       fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;

       /// The axis-aligned box that contains the whole object, or `None` when the object has no
       /// finite box.
       fn bounding_box(&self) -> Option<Aabb>;
   }
   ```

4. `src/hittable.rs:60-71`, `HittableList::hit` - test the box before the object:

   ```rust
   // before
   for object in &self.objects {
       let limit = nearest.map_or(t_max, |hit| hit.t);
       if let Some(hit) = object.hit(ray, t_min, limit) {
           nearest = Some(hit);
       }
   }

   // after
   for object in &self.objects {
       let limit = nearest.map_or(t_max, |hit| hit.t);
       if object
           .bounding_box()
           .is_some_and(|bounds| !bounds.intersects(ray, t_min, limit))
       {
           continue;
       }
       if let Some(hit) = object.hit(ray, t_min, limit) {
           nearest = Some(hit);
       }
   }
   ```

5. `src/hittable.rs`, `impl Hittable for HittableList` - add the list's own method below `hit`:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       None
   }
   ```

   A list may hold an object with no box, so it reports none. No caller tests a list's box.

6. `src/sphere.rs`, imports and `impl Hittable for Sphere` - add `use crate::aabb::Aabb;` and the method:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       let radius = Vec3::new(self.radius, self.radius, self.radius);
       Some(Aabb::new(self.center - radius, self.center + radius))
   }
   ```

7. `src/triangle.rs`, imports and `impl Hittable for Triangle` - add `use crate::aabb::Aabb;` and the method:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       Some(Aabb::new(
           Vec3::new(
               self.a.x.min(self.b.x).min(self.c.x),
               self.a.y.min(self.b.y).min(self.c.y),
               self.a.z.min(self.b.z).min(self.c.z),
           ),
           Vec3::new(
               self.a.x.max(self.b.x).max(self.c.x),
               self.a.y.max(self.b.y).max(self.c.y),
               self.a.z.max(self.b.z).max(self.c.z),
           ),
       ))
   }
   ```

8. `src/plane.rs`, imports and `impl Hittable for Plane` - add `use crate::aabb::Aabb;` and the method:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       None
   }
   ```

9. `src/main.rs:3-14` - add `mod aabb;` as the first module declaration, before `mod camera;`. It needs no `use` line because no code in `main.rs` names `Aabb`.
10. `src/aabb.rs`, `src/triangle.rs` and `src/hittable.rs` - add the tests named in `Tests` below.
11. `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - in the repository map line, replace the fragment `` `hittable.rs` (hit record, the `Hittable` trait, the scene list), `material.rs` `` with `` `hittable.rs` (hit record, the `Hittable` trait, the scene list), `aabb.rs` (an axis-aligned bounding box), `material.rs` ``. Load the `agent-instructions` skill before this held edit. Change nothing else in the file.
12. `docs/` - no page changes. `docs/requirements.md` item 10 already states the box behavior, the plane exception and the list's box test, and `README.md` describes the product without listing modules.

**Callers / wiring to update:**
- `src/hittable.rs:43-46` - the `Hittable` trait gains `bounding_box`, so every impl below must implement it.
- `src/hittable.rs:60-71` - `HittableList::hit` gains the box test.
- `src/hittable.rs:60-71` - `impl Hittable for HittableList` gains `bounding_box`.
- `src/sphere.rs:20-46` - `impl Hittable for Sphere` gains `bounding_box`.
- `src/triangle.rs:19-45` - `impl Hittable for Triangle` gains `bounding_box`.
- `src/plane.rs:22-49` - `impl Hittable for Plane` gains `bounding_box`.
- `src/main.rs:3-14` - the module list gains `mod aabb;`.
- `src/main.rs:29-35` - `ray_colour` reads `world.hit` and needs no change.
- No other `impl Hittable` exists; grep `impl Hittable` across `src/` returns exactly the four impls above.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; `Aabb` is an in-memory value.

**Touched files:**
<!-- touched-files:start -->
- `src/aabb.rs` - created: `Aabb` with `Aabb::new`, `Aabb::intersects` and its box test
- `src/hittable.rs` - changed: the trait gains `bounding_box`, the list tests a box before each object, the list reports no box, and a culling test
- `src/sphere.rs` - changed: `Sphere` reports the box around its center and radius
- `src/triangle.rs` - changed: `Triangle` reports the box spanning its three vertices, and its box test
- `src/plane.rs` - changed: `Plane` reports no box
- `src/main.rs` - changed: registers `mod aabb;`
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: the repository map names `aabb.rs`
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add any dependency to `Cargo.toml` and do not use `unsafe` (domain invariants 1 and 3).
- Do not change `HitRecord`, `HitRecord::new`, or any shape's `hit` rule, `(u, v)` or outward normal.
- Do not change `scene()`, the camera, `render`, `ray_colour`, `WIDTH`, `HEIGHT`, the output or the fixed scene.
- Do not add a BVH, split an object into smaller boxes, give a plane a box, cull the list's own box, or add a second traversal path.
- Do not add an epsilon, widen a box beyond its shape, or clamp `t`.
- Do not touch `docs/`, `README.md`, `Cargo.toml` or another plan's files, and do not write plan or phase references in code comments.

**Tests:**
- New (3 functions):
  - `src/aabb.rs` `mod tests`: `a_ray_intersects_a_box_only_across_its_slabs` - box `Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0))`; every call passes `t_min = 0.001` and `t_max = f64::INFINITY`; a ray `Ray::new(Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 0.0, -1.0))` intersects it; a ray `Ray::new(Vec3::new(2.0, 0.0, 2.0), Vec3::new(0.0, 0.0, -1.0))` misses it; a ray `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0))`, whose direction is parallel to two slabs and whose origin is inside the box, intersects it.
  - `src/triangle.rs` `mod tests`: `the_bounding_box_spans_the_three_vertices` - triangle `Triangle::new(Vec3::new(0.8, 0.0, -1.0), Vec3::new(2.0, 0.0, -1.0), Vec3::new(0.8, 1.4, -1.0))`; `triangle.bounding_box()` is `Some` with `min == Vec3::new(0.8, 0.0, -1.0)` and `max == Vec3::new(2.0, 1.4, -1.0)`.
  - `src/hittable.rs` `mod tests`: `the_list_skips_an_object_whose_box_the_ray_misses` - add a private `struct ObjectWithMissedBox` that implements `Hittable`, returns `Some(HitRecord::new(...))` from `hit` whenever asked, and returns `Some(Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)))` from `bounding_box`; add it to a `HittableList`; `world.hit(&Ray::new(Vec3::new(5.0, 5.0, 5.0), Vec3::new(0.0, 0.0, -1.0)), 0.001, f64::INFINITY)` is `None`, proving the list never asked the object because its box is missed.
- Changed: none. Deleted: none.
- Fast gate: `cargo test` (all named tests), then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image is required because `HittableList::hit` changes the render path, and culling must not change any pixel. After the edits, run `cargo run --release > /tmp/opencode/render-b3-after.ppm`, run `cmp /tmp/opencode/render-b3-before.ppm /tmp/opencode/render-b3-after.ppm` and require no output, then open `/tmp/opencode/render-b3-after.ppm` and confirm the triangle in the upper right and both spheres are unchanged. Agent-generation gate: none. If `cmp` reports a difference, stop and report the first differing pixel rather than accepting a changed image.
- Slow gate (>2 minutes): none.

**User test (acceptance):**
- **Executor:** not required.
- Not required - automated phase gates prove acceptance: the box test proves the slab rule, the triangle box test proves the box spans the vertices, the list test proves the skip, and the byte-identical rendered image proves every hit and pixel is unchanged.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Aabb::intersects` returns true when the ray's interval overlaps the box and false otherwise, including a ray parallel to a slab.
- [ ] `Sphere` and `Triangle` report a box that contains the whole shape, and `Plane` returns `None`.
- [ ] `HittableList::hit` skips an object whose box the ray misses and returns the same nearest hit for every other ray.
- [ ] The rendered PPM at the tested head is byte-identical to the baseline PPM from the clean B2 head.
- [ ] `src/main.rs` registers `mod aabb;` and the scene, camera, output and hit rules are unchanged.
- [ ] `AGENT-INSTRUCTIONS/LOCAL/project.md` names `aabb.rs`; no `docs/` page is stale or wrong, and none refers to a plan.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added, 0 changed. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate from `AGENT-INSTRUCTIONS/LOCAL/gates.md` pass; no slow gate applies.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists; no separate user test was required.
- [ ] On passing evidence: compress this file into `done/B3-bounding-boxes.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.

**Exit:** the scene list skips every object whose box the ray misses, the rendered image is byte-identical to B2's image, and all gates are green.
