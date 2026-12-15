## Phase B3 - Bounding boxes

**Status:** active.
**Depends on:** B2 (done; `phases/done/B2-planes-and-triangles.md` freezes `Plane` and `Triangle` as
full `Hittable` shapes through `HitRecord::new`).
**Scope:** `src/aabb.rs` holds `Aabb` with a slab ray test. The `Hittable` trait gains
`bounding_box` returning `Option<Aabb>`; `Sphere`, `Triangle`, `Plane` and `HittableList` implement
it, and `HittableList::hit` skips an object whose box the ray misses. No hit maths, material, scene,
output or command-line change.
**Gate level:** standard - a bounded addition behind the existing trait, guarded by the existing
tests and the unchanged rendered image.
**Simplicity statement:** the phase handles slab tests only. It deliberately does not build a BVH or
any acceleration tree, does not pad boxes with an epsilon (a flat triangle's box has zero thickness
on one axis and the slab test accepts a single-point interval), does not cache a box inside any
shape, and does not change any `hit` signature. No legacy or defensive code is added or deleted.

**Current state (verified):**
- `src/hittable.rs:42-45` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> }`
  with a doc comment on `hit`; the new method follows the same style.
- `src/hittable.rs:59-70` - `HittableList::hit` loops over `objects`, narrows the limit to the
  nearest hit, and calls each object's `hit`. The box test inserts before that call, using the same
  `t_min` and limit.
- `src/hittable.rs:53-57` - `HittableList::add` is the only other list method; `bounding_box` for the
  list folds the child boxes (step 3).
- `src/sphere.rs:8-17` - `Sphere { center, radius }` with `pub fn new`; its box is centre plus and
  minus the radius on every axis.
- `src/plane.rs:34-50` - `Plane::hit` (the plane is infinite); `src/plane.rs:52-74` - its tests,
  whose front-hit test gains one assertion in step 4.
- `src/triangle.rs:7-17` - `Triangle { v0, v1, v2 }`; its box is the componentwise min and max of
  the three vertices, with zero thickness on the axis the triangle is flat against.
- `src/vec3.rs:5-15` - `Vec3` derives `Clone, Copy, Debug, PartialEq` and exposes `x`, `y`, `z`;
  `Add`/`Sub` exist at lines 39-54. No componentwise min or max helper exists, so the folds write
  `f64::min`/`f64::max` per component.
- `src/ray.rs:6-18` - `Ray` exposes `origin` and `direction` as `pub` fields.
- `src/main.rs:3-13` - module list in alphabetical order (`camera`, `hittable`, `plane`, `ray`,
  `rng`, `sphere`, `triangle`, `vec3`); `aabb` goes first.
- `docs/requirements.md` item 10 - every object reports an axis-aligned bounding box, the scene list
  tests the box before the object, and an infinite plane has no box and is always tested. This
  phase makes that statement true.

**Read first (do not invent):**
- `src/hittable.rs` - the trait, `HitRecord::new`, and the `HittableList::hit` loop the box test
  joins.
- `src/sphere.rs`, `src/plane.rs`, `src/triangle.rs` - the three shapes and their test style.
- `src/vec3.rs`, `src/ray.rs` - component access, `PartialEq`, operators, and the ray fields.
- `docs/requirements.md` items 9 and 10 - the bounding-box requirement, including the plane rule.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image command for the
  current no-command-line `main`.

**Build plan:**

1. `src/aabb.rs` (created):

   ```rust
   //! Axis-aligned bounding boxes.

   use crate::ray::Ray;
   use crate::vec3::Vec3;

   #[derive(Clone, Copy, Debug, PartialEq)]
   pub struct Aabb {
       pub minimum: Vec3,
       pub maximum: Vec3,
   }

   impl Aabb {
       pub fn new(minimum: Vec3, maximum: Vec3) -> Self {
           Aabb { minimum, maximum }
       }

       pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
           let mut t_min = t_min;
           let mut t_max = t_max;
           for (origin, direction, minimum, maximum) in [
               (ray.origin.x, ray.direction.x, self.minimum.x, self.maximum.x),
               (ray.origin.y, ray.direction.y, self.minimum.y, self.maximum.y),
               (ray.origin.z, ray.direction.z, self.minimum.z, self.maximum.z),
           ] {
               if direction == 0.0 {
                   if origin < minimum || origin > maximum {
                       return false;
                   }
                   continue;
               }
               let inv_direction = 1.0 / direction;
               let mut t0 = (minimum - origin) * inv_direction;
               let mut t1 = (maximum - origin) * inv_direction;
               if inv_direction < 0.0 {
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

   The zero-direction branch is the only special case: a ray parallel to an axis either lies inside
   that slab for its whole length or never enters the box. The rejection is the strict
   `t_max < t_min`, so a flat triangle's single-point interval still counts as a box hit and the
   object test decides.

2. `src/hittable.rs`:
   - Add `use crate::aabb::Aabb;` after the module header line.
   - Trait: after `hit`, add
     `/// The axis-aligned bounding box, or `None` for a shape with no box (an infinite plane).`
     and `fn bounding_box(&self) -> Option<Aabb>;`.
   - `HittableList::hit`: inside the existing loop, after computing `limit` and before the object's
     `hit` call, add:

     ```rust
     if let Some(bounding_box) = object.bounding_box() {
         if !bounding_box.hit(ray, t_min, limit) {
             continue;
         }
     }
     ```

     A `None` box (a plane) falls through and the object is always tested.
   - `HittableList::bounding_box`: fold the child boxes, returning `None` when the list is empty or
     any child returns `None` (the `?` below gives both):

     ```rust
     fn bounding_box(&self) -> Option<Aabb> {
         let mut result: Option<Aabb> = None;
         for object in &self.objects {
             let object_box = object.bounding_box()?;
             result = Some(match result {
                 None => object_box,
                 Some(found) => Aabb::new(
                     Vec3::new(
                         found.minimum.x.min(object_box.minimum.x),
                         found.minimum.y.min(object_box.minimum.y),
                         found.minimum.z.min(object_box.minimum.z),
                     ),
                     Vec3::new(
                         found.maximum.x.max(object_box.maximum.x),
                         found.maximum.y.max(object_box.maximum.y),
                         found.maximum.z.max(object_box.maximum.z),
                     ),
                 ),
             });
         }
         result
     }
     ```

3. Shape implementations:
   - `src/sphere.rs`: add `use crate::aabb::Aabb;` beside the other imports. In `impl Hittable for
     Sphere`, add `bounding_box` returning
     `Some(Aabb::new(self.center - offset, self.center + offset))` where
     `offset = Vec3::new(self.radius, self.radius, self.radius)`.
   - `src/triangle.rs`: add `use crate::aabb::Aabb;`. Add `bounding_box` returning `Some` of the
     componentwise min and max of `v0`, `v1`, `v2`, written per component with
     `f64::min`/`f64::max` chains as in step 2.
   - `src/plane.rs`: add `bounding_box` returning `None`. No new import.
   - No `hit` method changes in any shape.

4. `src/main.rs`: add `mod aabb;` as the first module declaration. Nothing else changes: the scene,
   camera, render loop and output stay as they are.

5. Tests (step 6 below), then no `docs/` change: `docs/requirements.md` item 10 already states this
   behaviour, and `README.md` names no module, so both stay accurate.

6. Tests, exactly as named under `Tests`; no existing test changes except the one added assertion in
   `src/plane.rs`.

**Callers / wiring to update:**
- `src/main.rs` module list (step 4) - the only registration `aabb` needs.
- `src/hittable.rs` `HittableList::hit` - gains the box test before each object call (step 2).
- `src/sphere.rs`, `src/plane.rs`, `src/triangle.rs`, `HittableList` - each gains the trait's new
  required method (steps 2 and 3); every `Hittable` implementor in `src/` is one of these four.
- No other file names `Aabb` (it is new) and no caller of `Hittable::hit` changes.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; boxes are computed on demand and hits
  remain in-memory values.

**Touched files:**
<!-- touched-files:start -->
- `src/aabb.rs` - created: `Aabb` with `minimum`/`maximum`, `Aabb::new`, and the slab `hit` test
- `src/hittable.rs` - changed: `Hittable::bounding_box` required method; `HittableList::hit` tests each box before its object; `HittableList::bounding_box` folds child boxes
- `src/sphere.rs` - changed: `bounding_box` returns centre plus/minus radius; one new test
- `src/triangle.rs` - changed: `bounding_box` returns the componentwise vertex span; one new test
- `src/plane.rs` - changed: `bounding_box` returns `None`; one assertion added to an existing test
- `src/main.rs` - changed: registers the `aabb` module
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add any dependency to `Cargo.toml` and do not use `unsafe` (domain invariants 1 and 3).
- Do not change any shape's `hit` maths or signature, the scene, the camera, or the output.
- Do not pad a box with an epsilon, and do not reject a box interval with `t_max <= t_min`: the
  strict `<` in `Aabb::hit` is what lets a flat triangle's zero-thickness box pass to the object
  test.
- Do not build a BVH, a tree, a cache of boxes, or a second box-union helper; the list folds inline
  as written.
- Do not return `Some` from `Plane::bounding_box`, and do not skip a `None`-boxed object in
  `HittableList::hit`.
- Do not add a `material` field or parameter anywhere; it arrives only at the release merge.
- Do not touch `docs/`, `README.md`, `Cargo.toml` or another plan's files.

**Tests:**
- New (3 functions, the REPO-RULES §3a maximum):
  - `src/aabb.rs` `a_ray_through_the_box_hits_and_a_ray_beside_it_misses`: box
    `Aabb::new(Vec3::new(-1.0, -1.0, -3.0), Vec3::new(1.0, 1.0, -1.0))`; ray
    `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0))` hits (`true`) with
    `(0.001, f64::INFINITY)`; ray `Ray::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0))`
    misses (`false`).
  - `src/sphere.rs` `the_sphere_bounding_box_spans_the_center_plus_and_minus_the_radius`:
    `Sphere::new(Vec3::new(0.0, 0.0, -2.0), 0.5).bounding_box()` equals
    `Some(Aabb::new(Vec3::new(-0.5, -0.5, -2.5), Vec3::new(0.5, 0.5, -1.5)))`.
  - `src/triangle.rs` `the_triangle_bounding_box_spans_its_vertices_componentwise`: the triangle
    from the existing barycentric test, `Triangle::new(Vec3::new(0.0, 0.0, -2.0),
    Vec3::new(2.0, 0.0, -2.0), Vec3::new(0.0, 2.0, -2.0))`, has box `Some(Aabb::new(Vec3::new(0.0,
    0.0, -2.0), Vec3::new(2.0, 2.0, -2.0)))`, the flat-axis span included.
- Changed: `src/plane.rs` `a_ray_hitting_the_plane_front_carries_modulo_texture_coordinates` gains
  `assert!(plane.bounding_box().is_none());`. Deleted: none.
- Fast gate: `cargo test`, then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`,
  `git diff --check`.
- Conditional gates: rendered image, because `HittableList::hit` changes which objects the render
  tests. The image must be byte-for-byte the B2 image in kind: render with
  `cargo run --release > /tmp/opencode/render-b3.ppm` and check the acceptance pixel below.
  Agent-generation gate: none.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- Run the rendered-image command above. In the 200 by 100 PPM, pixel column 62, row 33 from the top
  (0-based) is still `127 127 255` and the triangle still shows in the upper-left sky, clear of both
  spheres: the box tests skip nothing that should be hit. The named tests prove the slab test and
  each shape's box; this render proves the list wiring.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Aabb::hit` returns `true` for a ray through the box and `false` beside it, including a ray
  whose direction component is zero on an axis.
- [ ] `Sphere::bounding_box` spans centre plus/minus radius, `Triangle::bounding_box` spans its
  vertices componentwise (zero thickness included), and `Plane::bounding_box` is `None`.
- [ ] `HittableList::hit` tests a `Some` box before its object and always tests a `None`-boxed
  object; `HittableList::bounding_box` folds child boxes and is `None` for an empty list or a list
  holding a plane.
- [ ] Named tests pass; the plane test's added assertion passes.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added, 1 test changed with
  one added assertion, 0 deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate pass; no slow gate applies.
- [ ] No `docs/` page needed a change; `docs/requirements.md` item 10 is accurate.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists.
- [ ] On passing evidence: compress this file into `phases/done/B3-bounding-boxes.md` (frozen
  contract only) and flip the `full-plan.md` status row to `done`.

**Exit:** every shape reports its box (the plane reports none), the scene list tests each box before
its object, and the rendered image is unchanged.
