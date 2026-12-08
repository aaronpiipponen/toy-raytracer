## Phase B3 - Bounding boxes

**Status:** active.
**Depends on:** B2 (`phases/done/B2-planes-and-triangles.md`): `Sphere`, `Plane` and `Triangle` are
`Hittable` and build every record through `HitRecord::new`; `HittableList::hit` is the scene traversal.
**Scope:** an `Aabb` type in a new `src/aabb.rs`, a `bounding_box` method on `Hittable` that defaults to
no box, `Sphere` and `Triangle` reporting their boxes, and `HittableList::hit` testing an object's box
before the object. The phase also fixes the two carried-over doc comments in `src/plane.rs` and
`src/triangle.rs`. The rendered image stays the same. No BVH, no box for a plane or the scene list,
no material, camera, output or command-line change.
**Gate level:** standard - one new geometry type and one traversal change against the existing
`Hittable` seam, with the fixed scene's image unchanged and no data, credential or cross-package seam.
**Simplicity statement:** a box comes from two corners and is tested with the slab method. The phase
adds no hierarchy, splitting, sorting or scene-level union, and no padding or epsilon. A zero direction
component is handled by an exact zero test instead of a division, and a zero-extent box (the triangle's
plane) is a valid box. Nothing is recovered from NaN input because none exists.

**Current state (verified):**
- `src/aabb.rs` - does not exist.
- `src/hittable.rs:43-46` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }`, with a doc comment above `hit`.
- `src/hittable.rs:49-58` - `pub struct HittableList { pub objects: Vec<Box<dyn Hittable>> }` and `pub fn add(&mut self, object: Box<dyn Hittable>)`.
- `src/hittable.rs:60-71` - `impl Hittable for HittableList::hit` keeps the nearest record and calls each `object.hit(ray, t_min, limit)` with `limit = nearest.map_or(t_max, |hit| hit.t)`.
- `src/hittable.rs:3-4` - imports `crate::ray::Ray` and `crate::vec3::Vec3`.
- `src/sphere.rs:9-18` - `pub struct Sphere { pub center: Vec3, pub radius: f64 }` and `Sphere::new`.
- `src/sphere.rs:20-46` - `impl Hittable for Sphere::hit`; `src/sphere.rs:48-93` - its tests module.
- `src/triangle.rs:8-18` - `pub struct Triangle { pub a: Vec3, pub b: Vec3, pub c: Vec3 }` and `Triangle::new(a, b, c)` with no doc comment.
- `src/triangle.rs:20-48` - `impl Hittable for Triangle::hit`; `src/triangle.rs:50-71` - its tests module.
- `src/plane.rs:13-21` - `Plane::new(point, normal)`, whose doc comment is `/// A plane through `point`; `normal` is scaled to unit length.`.
- `src/plane.rs:23-40` - `impl Hittable for Plane::hit`.
- `src/main.rs:3-13` - the module list `mod camera; mod hittable; #[allow(dead_code)] mod plane; mod ray; #[allow(dead_code)] mod rng; mod sphere; mod triangle; mod vec3;`.
- `src/main.rs:49-61` - `render` builds a `Camera` and calls `ray_colour`; `src/main.rs:28-34` - `ray_colour` calls `world.hit(ray, 0.001, f64::INFINITY)`.
- `src/main.rs:91-118` - the tests module; its three tests pin the sphere centre, the top row and the triangle pixel.
- `src/vec3.rs:38-43,45-50,59-64` - `Add`, `Sub` and `Mul<f64>` for `Vec3`; `src/vec3.rs:5-10` - `Vec3` with public `x`, `y`, `z` and `PartialEq`.
- `src/ray.rs:6-9` - `Ray { pub origin: Vec3, pub direction: Vec3 }`; the direction is not normalized.
- `docs/requirements.md:29-30` - item 10 states the box behavior this phase makes real.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map line for `src/`, which does not yet name `aabb.rs`.

**Read first (do not invent):**
- `src/hittable.rs` - whole file; the trait and the `HittableList` traversal are the two seams this phase changes.
- `src/sphere.rs`, `src/triangle.rs`, `src/plane.rs` - the three `Hittable` implementations; each gains or inherits `bounding_box`.
- `src/vec3.rs` - whole file; `Vec3` fields and the `Add`, `Sub`, `Mul<f64>` operators the box construction uses.
- `src/ray.rs` - whole file; `Ray.origin`, `Ray.direction`, and the direction not being normalized.
- `src/main.rs` - whole file; the module list and the pixel tests that pin the unchanged image.
- `docs/requirements.md` item 10 - the behavior this phase delivers.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate commands.

**Build plan:**
1. `src/aabb.rs` - create the module with exactly this content:

   ```rust
   //! Axis-aligned bounding boxes.

   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// A box with faces perpendicular to the coordinate axes, from `min` to `max`.
   pub struct Aabb {
       pub min: Vec3,
       pub max: Vec3,
   }

   impl Aabb {
       /// Create a box that contains the two corners, whichever lies further along each axis.
       pub fn new(a: Vec3, b: Vec3) -> Self {
           Aabb {
               min: Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)),
               max: Vec3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)),
           }
       }

       /// Return whether the ray crosses the box with `t` in `t_min..=t_max`.
       pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
           let mut t_min = t_min;
           let mut t_max = t_max;
           for (origin, direction, min, max) in [
               (ray.origin.x, ray.direction.x, self.min.x, self.max.x),
               (ray.origin.y, ray.direction.y, self.min.y, self.max.y),
               (ray.origin.z, ray.direction.z, self.min.z, self.max.z),
           ] {
               if direction == 0.0 {
                   if origin < min || origin > max {
                       return false;
                   }
                   continue;
               }
               let inverse = 1.0 / direction;
               let mut near = (min - origin) * inverse;
               let mut far = (max - origin) * inverse;
               if near > far {
                   std::mem::swap(&mut near, &mut far);
               }
               if near > t_min {
                   t_min = near;
               }
               if far < t_max {
                   t_max = far;
               }
               if t_min > t_max {
                   return false;
               }
           }
           true
       }
   }
   ```

   The three axes run in one loop. A zero direction component keeps the current interval when the
   origin lies inside that slab and misses otherwise, so no division by zero occurs. The interval
   shrinks to the intersection of the three slabs, and the ray crosses the box when the interval does
   not invert. A zero-extent slab, such as the triangle's z extent, sets `near == far` and still
   reports a crossing.

2. `src/hittable.rs` - add `use crate::aabb::Aabb;` to the imports, then change the trait and the
   list traversal:
   - Trait (`src/hittable.rs:43-46`), after `hit`, add:

     ```rust
     /// The axis-aligned box that contains the object, when it reports one.
     fn bounding_box(&self) -> Option<Aabb> {
         None
     }
     ```

     The default reports no box, so a shape without a box is tested directly. `Plane` and
     `HittableList` keep the default and need no method.
   - `impl Hittable for HittableList` (`src/hittable.rs:60-71`) - keep the nearest-record loop and
     insert the box test before the object call, so the loop body reads:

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

     The box test uses the same `t_min` and the current `limit`, so an object whose box lies beyond
     the nearest hit is skipped as well.

3. `src/sphere.rs` - add `use crate::aabb::Aabb;` to the imports and, inside
   `impl Hittable for Sphere` after `hit`, add:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       let extent = Vec3::new(self.radius, self.radius, self.radius);
       Some(Aabb::new(self.center - extent, self.center + extent))
   }
   ```

4. `src/triangle.rs` - add `use crate::aabb::Aabb;` to the imports and, inside
   `impl Hittable for Triangle` after `hit`, add:

   ```rust
   fn bounding_box(&self) -> Option<Aabb> {
       let min = Vec3::new(
           self.a.x.min(self.b.x).min(self.c.x),
           self.a.y.min(self.b.y).min(self.c.y),
           self.a.z.min(self.b.z).min(self.c.z),
       );
       let max = Vec3::new(
           self.a.x.max(self.b.x).max(self.c.x),
           self.a.y.max(self.b.y).max(self.c.y),
           self.a.z.max(self.b.z).max(self.c.z),
       );
       Some(Aabb::new(min, max))
   }
   ```

5. `src/plane.rs` and `src/triangle.rs` - apply the two carried-over doc comments from B2, with no
   behavior change:
   - `src/plane.rs:14` - replace `/// A plane through `point`; `normal` is scaled to unit length.` with
     `/// Create a plane through `point` with `normal` scaled to unit length.`
   - `src/triangle.rs:14-15` - add `/// Create a two-sided triangle from vertices `a`, `b` and `c`.`
     directly above `pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Self`.

6. `src/main.rs` (`src/main.rs:3-13`) - add `mod aabb;` as the first module line, before
   `mod camera;`. Nothing else in `src/main.rs` changes: no `Aabb` value is built there and the
   render loop, `ray_colour` and the tests stay as they are.

7. `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - load the `my-workflow` skill first, because an edit under
   `AGENT-INSTRUCTIONS/` outside `PLANS/` is held otherwise. Then add `aabb.rs` (an axis-aligned
   bounding box) to the `src/` map line, keeping the rest of the line and the file unchanged.

8. `docs/` - no page change. `docs/requirements.md` item 10 already states the box behavior, nothing
   it says becomes wrong, and `README.md` names no shape or box.

**Callers / wiring to update:**
- `src/hittable.rs:3-4` - imports gain `Aabb`.
- `src/hittable.rs:43-46` - the `Hittable` trait gains `bounding_box` with the `None` default.
- `src/hittable.rs:60-71` - `HittableList::hit` tests each object's box before `object.hit`.
- `src/sphere.rs:3-7` - imports gain `Aabb`; `impl Hittable for Sphere` gains `bounding_box`.
- `src/triangle.rs:3-5` - imports gain `Aabb`; `impl Hittable for Triangle` gains `bounding_box`.
- `src/plane.rs` - no method added; it keeps the default. Only its `Plane::new` doc comment changes.
- `src/main.rs:3-13` - the module list gains `aabb`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map gains `aabb.rs`.
- `src/ray.rs`, `src/camera.rs`, `src/vec3.rs`, `HitRecord` - no change.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; `Aabb` is an in-memory value.

**Touched files:**
<!-- touched-files:start -->
- `src/aabb.rs` - created: `Aabb` with corner normalization and the slab test, plus its tests module.
- `src/hittable.rs` - changed: the `Aabb` import, the `bounding_box` trait method with its `None` default, and the box test in `HittableList::hit`.
- `src/sphere.rs` - changed: the `Aabb` import, the sphere's `bounding_box`, and one box test.
- `src/triangle.rs` - changed: the `Aabb` import, the triangle's `bounding_box`, the carried-over `Triangle::new` doc comment, and one box test.
- `src/plane.rs` - changed: the carried-over `Plane::new` doc comment only.
- `src/main.rs` - changed: the module list gains `mod aabb;`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: the repository map names `aabb.rs`.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add any dependency to `Cargo.toml`, do not use `unsafe`, and keep rendering single-threaded
  (domain invariants 1 and 3).
- Do not give `Plane` or `HittableList` a `bounding_box` method; both keep the trait default of no box.
  Do not add a box union, a scene box, a BVH, sorting, splitting or padding.
- Do not change `Sphere`, `Triangle` or `Plane` hit math, `HitRecord`, `HitRecord::new`, `ray_colour`,
  `render`, `to_byte`, `write_ppm`, `Camera` or the output format. The rendered image must not change.
- Do not add epsilon handling, NaN guards or recovery branches to the slab test; the exact zero
  direction test is the whole special case.
- Do not touch `docs/`, `README.md` or `Cargo.toml`. The repository map line is the only documentation
  change, and it needs the `my-workflow` skill loaded first.
- Do not add plan or phase references in code comments, and do not narrate history in them.
- Do not add a fourth test function; the phase budget is three.

**Tests:**
- New (3 functions, the REPO-RULES §3a maximum for the phase, each proving a distinct behavior):
  - `src/aabb.rs` - `a_ray_hits_the_box_only_where_it_passes_through`:

    ```rust
    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_ray_hits_the_box_only_where_it_passes_through() {
            let bounds = Aabb::new(Vec3::new(1.0, 1.0, 1.0), Vec3::new(-1.0, -1.0, -1.0));
            let through = Ray::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 1.0));
            assert!(bounds.hit(&through, 0.001, f64::INFINITY));
            let beside = Ray::new(Vec3::new(2.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 1.0));
            assert!(!bounds.hit(&beside, 0.001, f64::INFINITY));
        }
    }
    ```

    The corners are given in reverse order, so the test fails if `Aabb::new` does not order them.
  - `src/sphere.rs` - `the_sphere_reports_a_box_around_its_center`, added to the existing tests
    module:

    ```rust
    #[test]
    fn the_sphere_reports_a_box_around_its_center() {
        let sphere = Sphere::new(Vec3::new(0.0, 0.0, -2.0), 0.5);
        let bounds = sphere.bounding_box().expect("the sphere has a box");
        assert_eq!(bounds.min, Vec3::new(-0.5, -0.5, -2.5));
        assert_eq!(bounds.max, Vec3::new(0.5, 0.5, -1.5));
    }
    ```

  - `src/triangle.rs` - `the_triangle_reports_a_box_around_its_vertices`, added to the existing tests
    module:

    ```rust
    #[test]
    fn the_triangle_reports_a_box_around_its_vertices() {
        let triangle = Triangle::new(
            Vec3::new(0.0, 0.0, -2.0),
            Vec3::new(1.0, 0.0, -2.0),
            Vec3::new(0.0, 1.0, -2.0),
        );
        let bounds = triangle.bounding_box().expect("the triangle has a box");
        assert_eq!(bounds.min, Vec3::new(0.0, 0.0, -2.0));
        assert_eq!(bounds.max, Vec3::new(1.0, 1.0, -2.0));
    }
    ```

  - No test is added for `Plane` or `HittableList` reporting no box: both use the trait default rather
    than code of their own. The unchanged image and the existing scene tests prove the cull does not
    drop a visible hit.
- Changed: none. Deleted: none.
- Fast gate: `cargo test` (the three named tests plus the existing suite), then `cargo build`,
  `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: the rendered-image gate is required because `HittableList::hit`, on the render
  path, changes, and the plan's move-on gate asks for the same image as before. Agent-generation
  gate: none, no subagent or model file changes.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- 1. Render the fixed scene: `cargo run --release > /tmp/opencode/render-b3.ppm`. It exits 0, and the
   file starts with `P3` followed by `200 100`.
- 2. Check the same pixels the B2 image had. `write_ppm` emits three header lines and then one pixel
   per line with three fields, so pixel row `r` and column `c` is file line `4 + r * 200 + c`. The
   pixel at row 50, column 40 is line 10044:
   `awk 'NR==10044 {print $1, $2, $3}' /tmp/opencode/render-b3.ppm` prints `127 127 255`. The pixel
   at row 50, column 20 is line 10024:
   `awk 'NR==10024 {print $1, $2, $3}' /tmp/opencode/render-b3.ppm` prints `192 217 255`.
- 3. Convert the PPM to PNG only to view it, with a temporary stdlib script outside the repository:

   ```python
   import struct, sys, zlib

   src, dst = sys.argv[1], sys.argv[2]
   data = open(src).read().split()
   assert data[0] == "P3"
   width, height = int(data[1]), int(data[2])
   values = list(map(int, data[4:]))
   raw = b"".join(
       b"\x00" + bytes(values[(y * width) * 3 : (y * width + width) * 3])
       for y in range(height)
   )

   def chunk(kind, payload):
       return (
           struct.pack(">I", len(payload))
           + kind
           + payload
           + struct.pack(">I", zlib.crc32(kind + payload) & 0xFFFFFFFF)
       )

   png = (
       b"\x89PNG\r\n\x1a\n"
       + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
       + chunk(b"IDAT", zlib.compress(raw))
       + chunk(b"IEND", b"")
   )
   open(dst, "wb").write(png)
   ```

   Run it as `python3 /tmp/opencode/ppm2png.py /tmp/opencode/render-b3.ppm /tmp/opencode/render-b3.png`
   and open the PNG. It shows the sphere, the ground and the darker blue triangle left of the sphere,
   exactly as in the B2 image. Delete the PPM, PNG and script when done.
- The fast tests already pin the sphere centre, the top row and the triangle pixel, so the image check
  adds the whole-scene confirmation that no visible hit was culled.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Aabb` exists with `new` and `hit`; `new` orders the two corners, and `hit` handles a zero
  direction component and a zero-extent slab without dividing by zero.
- [ ] `Hittable` has `bounding_box` with the `None` default; `Sphere` and `Triangle` override it, and
  `Plane` and `HittableList` do not.
- [ ] `HittableList::hit` tests each object's box against `t_min..limit` before `object.hit` and skips
  only when the box reports no crossing.
- [ ] The rendered image is unchanged: the named pixels match the B2 values, and the PNG shows the
  same scene.
- [ ] The carried-over doc comments are fixed: `Plane::new` has the imperative one-sentence doc
  comment, and `Triangle::new` has a doc comment.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added, 0 changed, 0 deleted.
  Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate from `AGENT-INSTRUCTIONS/LOCAL/gates.md`
  pass; no slow gate applies.
- [ ] The repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names `aabb.rs`;
  `docs/requirements.md` item 10 is accurate and no page refers to a plan.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists; no separate user test was required.
- [ ] On passing evidence: compress this file into `done/B3-bounding-boxes.md` (frozen contract only)
  and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote Z1 and detail it, unless the caller
  holds the plan.

**Exit:** the scene list tests each object's box before the object, the plane reports no box, and the
fixed scene renders the same image as before.
