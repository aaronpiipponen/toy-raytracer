## Phase B3 - Bounding boxes

**Status:** active.
**Depends on:** B2 (`done/B2-planes-and-triangles.md`): `Sphere`, `Plane` and `Triangle` all implement
`Hittable` and build their records through the six-argument `HitRecord::new`. B2r
(`done/B2r-release-merge-delta.md`) records that the release merge adds the material dimension; B3
builds against the six-argument record and does not act on that note.
**Scope:** add `src/aabb.rs` (an axis-aligned box from two opposite corners and a slab ray test), add a
required `bounding_box(&self) -> Option<Aabb>` method to the `Hittable` trait, implement it for
`Sphere` (a box around the centre) and `Triangle` (the box around the three vertices) and return `None`
for `Plane`, and make `HittableList::hit` test each object's box before the object. No material, no
change to the fixed scene, no command line or output change, and no change to `HitRecord`.
**Gate level:** standard - a bounded traversal change in the renderer with no durable state, config or
security seam; targeted box and list tests, the fast gate and a byte-identical rendered image prove it.
**Simplicity statement:** the box test does not pad a box, merge a list's child boxes into one, use an
epsilon, or handle a ray that starts exactly on a box face while running parallel to that face; the
fixed scene's camera rays have `direction.z = -1` and do not produce that case. A plane reports no box
and stays always tested. No legacy or defensive code is deleted, and no second traversal path or
per-shape branch in `main.rs` is added.

**Current state (verified):**
- `src/hittable.rs:43-46` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }`; the trait has exactly this one method.
- `src/hittable.rs:48-58` - `pub struct HittableList { pub objects: Vec<Box<dyn Hittable>> }` with `pub fn add(&mut self, object: Box<dyn Hittable>)`.
- `src/hittable.rs:60-71` - `impl Hittable for HittableList::hit` lowers the limit from the nearest record: `let limit = nearest.map_or(t_max, |hit| hit.t); if let Some(hit) = object.hit(ray, t_min, limit) { nearest = Some(hit); }`.
- `src/sphere.rs:9-18` - `pub struct Sphere { pub center: Vec3, pub radius: f64 }` and `Sphere::new(center, radius)`; `src/sphere.rs:20-46` - `impl Hittable for Sphere::hit`.
- `src/plane.rs:7-32` - `pub struct Plane { pub point: Vec3, pub normal: Vec3 }`, `Plane::new`, `u_axis`; `src/plane.rs:34-48` - `impl Hittable for Plane::hit`.
- `src/triangle.rs:7-19` - `pub struct Triangle { pub a: Vec3, pub b: Vec3, pub c: Vec3 }` and `Triangle::new`; `src/triangle.rs:21-46` - `impl Hittable for Triangle::hit`.
- `src/main.rs:3-12` - module list `camera, hittable, plane, ray, rng, sphere, triangle, vec3`; `src/main.rs:35-45` - `scene()`; `src/main.rs:26-33` - `ray_colour` calls `world.hit(ray, 0.001, f64::INFINITY)` and uses only `hit.normal`.
- `src/vec3.rs:5-10` - `pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }`; `src/vec3.rs:17-19` - `dot`; the component arithmetic in this module is `f64`.
- `src/ray.rs:5-18` - `Ray { pub origin: Vec3, pub direction: Vec3 }`, `Ray::new` and `Ray::at(t)`; the direction is not normalised.
- `docs/requirements.md:29-30` - item 10: every object reports an axis-aligned bounding box and the scene list tests the box before the object, while a plane has no box and is always tested.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map `src/` line. It names `plane.rs` and `triangle.rs` and does not yet name `aabb.rs`. It also names `material.rs`, which belongs to the other plan in the shared workspace; keep that entry untouched.
- `src/main.rs:90-106` - the two render tests `the_center_pixel_shows_the_sphere_facing_the_camera` and `the_top_row_is_sky`, both of which must keep their result.
- No `aabb` module, `Aabb` type or `bounding_box` method exists anywhere in `src/` (grep confirmed), and `Hittable` has exactly four implementors: `Sphere`, `Plane`, `Triangle` and `HittableList`.

**Read first (do not invent):**
- `src/hittable.rs` - whole file: the trait, `HittableList` and its `hit` loop.
- `src/sphere.rs`, `src/plane.rs`, `src/triangle.rs` - the three shape `Hittable` impls and their constructors.
- `src/ray.rs`, `src/vec3.rs` - `Ray` and the `Vec3` fields and operators; use only these.
- `src/main.rs` - whole file: the module list, `scene()` and the two render tests.
- `docs/requirements.md` item 10 - the box report and the list's box test this phase makes real.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - hard invariants: no dependency, single-threaded, no `unsafe`; one concept per module; every module starts with a `//!` line.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image conditional gate.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the module header, doc comments and test names.

**Build plan:**
1. `src/aabb.rs` (create) - header `//! Axis-aligned bounding boxes.` and this production code exactly:

   ```rust
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// An axis-aligned box between two opposite corners.
   pub struct Aabb {
       pub min: Vec3,
       pub max: Vec3,
   }

   impl Aabb {
       /// Build a box from two opposite corners.
       pub fn new(min: Vec3, max: Vec3) -> Self {
           Aabb { min, max }
       }

       /// Return whether the ray meets the box with `t` in `t_min..t_max`.
       pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
           let mut nearest = t_min;
           let mut farthest = t_max;
           for (origin, direction, min, max) in [
               (ray.origin.x, ray.direction.x, self.min.x, self.max.x),
               (ray.origin.y, ray.direction.y, self.min.y, self.max.y),
               (ray.origin.z, ray.direction.z, self.min.z, self.max.z),
           ] {
               let inverse = 1.0 / direction;
               let first = (min - origin) * inverse;
               let second = (max - origin) * inverse;
               nearest = nearest.max(first.min(second));
               farthest = farthest.min(first.max(second));
               if nearest > farthest {
                   return false;
               }
           }
           true
       }
   }
   ```

   Below the `impl`, add a `#[cfg(test)] mod tests` holding the two box tests named in Tests.

2. `src/hittable.rs` - add `use crate::aabb::Aabb;` beside the existing `use crate::ray::Ray;` and
   `use crate::vec3::Vec3;`. Add the second trait method to `Hittable`:

   ```rust
   /// Return the axis-aligned box that contains the object, or `None` when no finite box contains it.
   fn bounding_box(&self) -> Option<Aabb>;
   ```

   In `impl Hittable for HittableList`, add `fn bounding_box(&self) -> Option<Aabb> { None }` with the
   doc comment `/// A list is a scene and has no finite box of its own, so it is always tested.`, and
   change `hit` to compute `limit` once per object, test the object's box, then hit the object:

   ```rust
   fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
       let mut nearest: Option<HitRecord> = None;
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
       nearest
   }
   ```

   Below `impl Hittable for HittableList`, add a `#[cfg(test)] mod tests` holding the list test named
   in Tests together with the private test object it needs.

3. `src/sphere.rs` - add `use crate::aabb::Aabb;` beside the existing imports and add this method to
   `impl Hittable for Sphere`, after `hit`:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       let radius = Vec3::new(self.radius, self.radius, self.radius);
       Some(Aabb::new(self.center - radius, self.center + radius))
   }
   ```

4. `src/plane.rs` - add `use crate::aabb::Aabb;` beside the existing imports and add this method to
   `impl Hittable for Plane`, after `hit`:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       None
   }
   ```

5. `src/triangle.rs` - add `use crate::aabb::Aabb;` beside the existing imports and add this method to
   `impl Hittable for Triangle`, after `hit`:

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

   The box uses the three vertices as given and does not depend on their winding.

6. `src/main.rs` - add `mod aabb;` before `mod camera;`, so the module list starts
   `aabb, camera, hittable, plane, ray, rng, sphere, triangle, vec3`. No other line changes.

7. `AGENT-INSTRUCTIONS/LOCAL/project.md` - load the `agent-instructions` skill first (edits under
   `AGENT-INSTRUCTIONS/` outside `PLANS/` are held otherwise), then add `aabb.rs` (an axis-aligned
   bounding box and its ray test) after `camera.rs` on the `Repository map:` `src/` line. Keep every
   other file name and description on the line exactly as it is.

**Callers / wiring to update:**
- `src/hittable.rs:43-46` - the trait gains the required `bounding_box` method; every implementor must
  add it: `Sphere`, `Plane`, `Triangle` and `HittableList` (steps 2 to 5). No other type implements
  `Hittable` (grep confirmed).
- `src/hittable.rs:60-71` - `HittableList::hit` consults `object.bounding_box()` before
  `object.hit`.
- `src/main.rs:3-12` - the module list gains `mod aabb;`.
- `src/main.rs:26-33` - `ray_colour` keeps calling `world.hit` unchanged; the trait method addition
  needs no edit there.
- `src/main.rs:35-45` - `scene()` is unchanged: the two spheres and the triangle stay as they are.
- No other file constructs `HitRecord` or calls `Hittable::hit`.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; `Aabb` is an in-memory value built per hit
  test and stored nowhere.

**Touched files:**
<!-- touched-files:start -->
- `src/aabb.rs` - created: the `Aabb` type, `Aabb::new`, the slab `hit` test, with a tests module.
- `src/hittable.rs` - changed: the `bounding_box` trait method, the `HittableList` box report and box check in `hit`, and a tests module.
- `src/sphere.rs` - changed: `Sphere::bounding_box` returns the box around the centre.
- `src/plane.rs` - changed: `Plane::bounding_box` returns `None`.
- `src/triangle.rs` - changed: `Triangle::bounding_box` returns the box around the three vertices.
- `src/main.rs` - changed: the `mod aabb;` declaration.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: the repository map names `aabb.rs`.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded (domain invariants 1 and 3).
- Do not change `HitRecord`, `HitRecord::new`, `Hittable::hit`, `ray_colour`, `render`, `write_ppm`,
  `scene()`, the two render tests or the three shapes' existing `hit` bodies; the trait gains exactly
  one method and each implementor adds it.
- Do not add a default body to `bounding_box`; every implementor states its box explicitly, so a shape
  cannot silently opt out.
- Do not pad, shrink or reorder boxes, add a second box test or epsilon, or cache a box. `Aabb` is built
  on demand and used once.
- Do not add a per-shape branch in `main.rs` or a second traversal path; every object is tested only
  through `HittableList`.
- Do not add a material field, a `material` module or a `Material` import; the six-argument
  `HitRecord::new` contract of `done/B2r-release-merge-delta.md` holds until the release merge.
- Code comments and docs never mention a plan or phase.
- Do not change `docs/` (item 10 already states this behavior), `README.md`, `Cargo.toml`, or the
  `material.rs` entry in the shared repository map; the only file outside `src/` is the repository map.

**Tests:**
- New (3 functions, the REPO-RULES §3a cap; not a quota), in the `#[cfg(test)] mod tests` blocks
  named in Build plan steps 1 and 2:
  - `src/aabb.rs` - `a_ray_through_the_box_hits_it` and `a_ray_beside_the_box_misses`:

    ```rust
    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_ray_through_the_box_hits_it() {
            let bounds = Aabb::new(Vec3::new(-1.0, -1.0, -2.0), Vec3::new(1.0, 1.0, -1.0));
            let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
            assert!(bounds.hit(&ray, 0.001, f64::INFINITY));
        }

        #[test]
        fn a_ray_beside_the_box_misses() {
            let bounds = Aabb::new(Vec3::new(-1.0, -1.0, -2.0), Vec3::new(1.0, 1.0, -1.0));
            let ray = Ray::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
            assert!(!bounds.hit(&ray, 0.001, f64::INFINITY));
        }
    }
    ```

    The second ray runs parallel to the box and outside its x range, so the x slab is empty and the
    test returns `false`.
  - `src/hittable.rs` - `the_list_skips_an_object_whose_box_the_ray_misses`:

    ```rust
    #[cfg(test)]
    mod tests {
        use super::*;

        /// A shape every ray hits, with a box away from the ray.
        struct OutsideTheBox;

        impl Hittable for OutsideTheBox {
            fn hit(&self, ray: &Ray, _t_min: f64, _t_max: f64) -> Option<HitRecord> {
                Some(HitRecord::new(
                    ray,
                    1.0,
                    ray.at(1.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    0.0,
                    0.0,
                ))
            }

            fn bounding_box(&self) -> Option<Aabb> {
                Some(Aabb::new(
                    Vec3::new(10.0, 10.0, -2.0),
                    Vec3::new(11.0, 11.0, -1.0),
                ))
            }
        }

        #[test]
        fn the_list_skips_an_object_whose_box_the_ray_misses() {
            let mut world = HittableList::default();
            world.add(Box::new(OutsideTheBox));
            let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
            assert!(world.hit(&ray, 0.001, f64::INFINITY).is_none());
        }
    }
    ```

    The object's `hit` returns a record for every ray, so `None` from the list proves the box check
    runs before the object's `hit`.
- Changed: none. Deleted: none. Budget: 3 new, 0 changed, 0 deleted.
- Fast gate: `~/.cargo/bin/cargo test aabb`, `~/.cargo/bin/cargo test hittable`, then
  `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`,
  `~/.cargo/bin/cargo fmt --check`, `git diff --check`. `cargo` is not on `PATH`; call it from `~/.cargo/bin`.
- Conditional gates: rendered image - required as the phase's explicit milestone proof that the
  traversal change keeps the image byte for byte; agent generation and materials are not affected and
  not run.
- Slow gate (>2 minutes): none; the 200x100 render finishes in seconds.

**User test (acceptance):**
- **Executor:** not required.
- `Not required - automated phase gates prove acceptance`; the rendered-image conditional gate compares
  the image byte for byte and needs no visual judgment.
- The rendered-image gate steps: render `~/.cargo/bin/cargo run --release > /tmp/opencode/b3-before.ppm`
  from the unmodified `db9e98f` revision first, implement, then render
  `~/.cargo/bin/cargo run --release > /tmp/opencode/b3-after.ppm` and run
  `cmp /tmp/opencode/b3-before.ppm /tmp/opencode/b3-after.ppm`. Expected: `cmp` prints nothing and
  exits 0. A difference means the box test changed which object a ray hits; diagnose it, do not accept
  the difference.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/aabb.rs` exists with the `Aabb` type, `Aabb::new` and the slab `hit` test described above,
  and `Aabb::hit` uses one `t_min..t_max` interval with no epsilon.
- [ ] `Hittable` has the required `bounding_box` method with no default body; `Sphere` and `Triangle`
  return finite boxes and `Plane` and `HittableList` return `None`.
- [ ] `HittableList::hit` computes the nearest limit once per object, skips an object whose box the
  ray misses, and keeps the nearest record otherwise.
- [ ] `HitRecord`, `HitRecord::new`, `Hittable::hit`, `ray_colour`, `render`, `write_ppm`, `scene()`
  and the three shapes' existing `hit` bodies are unchanged; the fixed scene keeps its two spheres and
  one triangle.
- [ ] The rendered PPM is byte-identical to the `db9e98f` render, and both existing `src/main.rs`
  tests pass with no edit.
- [ ] Named tests pass; the fast gate passes.
- [ ] Test budget respected (REPO-RULES §3a); the receipt reports 3 added, 0 changed, 0 deleted test
  functions.
- [ ] `docs/requirements.md` item 10 is still accurate (no wording change is needed), no page or
  comment refers to a plan, and the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names
  `aabb.rs`.
- [ ] Safety commit on branch `plan-b`.
- [ ] Revision-bound verification receipt exists (base revision, tested head SHA, command results,
  omitted conditional gates with reasons, test-budget line); separate user acceptance was not required.
- [ ] On passing evidence: compress this file into `done/B3-bounding-boxes.md` (frozen contract only)
  and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote Z1 and detail it, unless a user gate
  or the end of the plan stops it.

**Exit:** every `Hittable` implementor reports its box, `HittableList` skips an object whose box the ray
misses, the rendered image is byte-identical to B2's, and the existing tests and gates stay green.
