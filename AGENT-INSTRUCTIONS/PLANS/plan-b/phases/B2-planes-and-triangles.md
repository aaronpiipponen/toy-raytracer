## Phase B2 - Planes and triangles

**Status:** active.
**Depends on:** B1 (`done/B1-face-side-and-texture-coordinates.md`): `HitRecord` already carries
`front_face`, `u` and `v`, and `HitRecord::new` is the only constructor and sets the ray-facing normal.
B2r (`done/B2r-release-merge-delta.md`) records that the release merge adds the material dimension;
B2 builds against the six-argument record and does not act on that note.
**Scope:** add `src/plane.rs` (an infinite plane from a point and a normal, with (u, v) from two
in-plane axes modulo 1) and `src/triangle.rs` (three vertices, a Möller-Trumbore hit, barycentric
(u, v)), wire both into the crate, and put one triangle into the fixed scene so the rendered image
shows it. The plane is not added to the fixed scene. No material, no bounding box, no command line or
output change. The release merge's `material: Rc<dyn Material>` field and its seven-argument
constructor stay out of this branch; `merge-resolution-plan-a-A2-plan-b-B2.md` holds that delta.
**Gate level:** standard - bounded runtime behaviour in the renderer (two new shapes and one scene
object) with no durable state, config or security seam; targeted module tests, the fast gate and the
rendered-image conditional gate are enough.
**Simplicity statement:** the plane handles any non-degenerate normal and the triangle is two-sided
with no back-face culling; the phase does not handle a zero-length plane normal, a zero-area or
degenerate triangle, a zero-length ray direction, or a ray exactly in a plane (it misses). There is
one parallel-ray threshold and no epsilon constant or helper beyond it. No legacy format, fallback
object, duplicate intersection path or per-shape branch in `main.rs` is added. It deletes two
carried-over plan-referencing comments and the now-unnecessary `dead_code` allowance on
`Vec3::cross`.

**Current state (verified):**
- `src/hittable.rs:6-21` - `#[derive(Clone, Copy, Debug)] pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub front_face: bool, pub u: f64, pub v: f64 }` with `point`, `front_face`, `u` and `v` carrying `#[allow(dead_code)]` because no non-test code reads them yet.
- `src/hittable.rs:23-41` - `impl HitRecord { pub fn new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64) -> Self }`; it computes `front_face = ray.direction.dot(outward_normal) < 0.0`, flips the normal when the ray hits the back face, and is the only constructor.
- `src/hittable.rs:43-46` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }` (unchanged by this phase).
- `src/hittable.rs:48-71` - `HittableList` with `pub fn add(&mut self, object: Box<dyn Hittable>)`; `hit` keeps the nearest record by lowering `t_max`, so a new shape needs no list change.
- `src/sphere.rs:20-46` - `impl Hittable for Sphere::hit` builds its record through `HitRecord::new(ray, t, point, outward_normal, u, v)`; the model for both new shapes.
- `src/main.rs:3-10` - module list: `mod camera; mod hittable; mod ray;` then `// Seeded randomness for the scattering and sampling the plans add.` and `#[allow(dead_code)] mod rng;`, then `mod sphere; mod vec3;`.
- `src/main.rs:14-18` - `use camera::Camera; use hittable::{Hittable, HittableList}; use ray::Ray; use sphere::Sphere; use vec3::{Colour, Vec3};`.
- `src/main.rs:32-37` - `fn scene() -> HittableList` adds `Sphere::new(Vec3::new(0.0, 0.0, -1.0), 0.5)` and `Sphere::new(Vec3::new(0.0, -100.5, -1.0), 100.0)`.
- `src/main.rs:24-30` - `ray_colour` reads only `hit.normal`; `src/main.rs:58-75` - `write_ppm`; `src/main.rs:77-80` - `main`; none changes.
- `src/main.rs:82-97` - tests `the_center_pixel_shows_the_sphere_facing_the_camera` and `the_top_row_is_sky` call `render`; the new triangle must not change either result.
- `src/vec3.rs:17-19` - `pub fn dot(self, other: Vec3) -> f64`; `src/vec3.rs:21-29` - `// For the triangle normals the geometry plan adds.` above `#[allow(dead_code)] pub fn cross(self, other: Vec3) -> Vec3`; `src/vec3.rs:31-38` - `length` and `unit`; the `Sub`, `Neg`, `Mul<f64>` and `Div<f64>` operators at `src/vec3.rs:47-80`.
- `src/ray.rs:11-18` - `Ray::new(origin, direction)` and `Ray::at(t)`; the direction is not normalised.
- `docs/requirements.md` items 9 and 10 - the plane/triangle scene capability and the bounds capability; item 10 is B3's.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - `Repository map:` line lists `src/` modules and does not yet name `plane.rs` or `triangle.rs`.
- Camera geometry: `src/camera.rs:15-28` gives a viewport of width 4 and height 2 at `z = -1`, so a point at `z = -2` appears at half its world x/y offset from the centre. `src/main.rs:20-21` renders 200x100.

**Read first (do not invent):**
- `src/hittable.rs` - whole file: `HitRecord`, `HitRecord::new`, the `Hittable` trait and `HittableList`.
- `src/sphere.rs` - whole file: the model `hit` implementation that calls `HitRecord::new`.
- `src/main.rs` - whole file: module list, imports, `scene()`, `render()`, the two tests.
- `src/vec3.rs` - `dot`, `cross`, `unit`, `Sub`, `Mul<f64>`, `Div<f64>`; use only these operators.
- `src/ray.rs` - `Ray.direction` is unnormalised; the intersections use it as given.
- `src/camera.rs` - the viewport shape used to place the scene triangle.
- `docs/requirements.md` items 8, 9 and 10 - the (u, v) rule and the shape capability this phase makes real.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - hard invariants: no dependency, single-threaded, no `unsafe`; one concept per module; every module starts with a `//!` line.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image conditional gate.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the module headers, doc comments, code comments and test names.

**Build plan:**
1. `src/plane.rs` (create) - header `//! Infinite planes.` and this production code exactly:

   ```rust
   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// An infinite plane through a point, with a unit normal.
   pub struct Plane {
       pub point: Vec3,
       pub normal: Vec3,
   }

   impl Plane {
       /// Return a plane through `point` with `normal` normalised.
       pub fn new(point: Vec3, normal: Vec3) -> Self {
           Plane {
               point,
               normal: normal.unit(),
           }
       }

       /// Return the axis that `u` is measured along: the world y axis crossed with the normal, or
       /// the world x axis when the normal is close to the y axis.
       fn u_axis(&self) -> Vec3 {
           let helper = if self.normal.y.abs() < 0.9 {
               Vec3::new(0.0, 1.0, 0.0)
           } else {
               Vec3::new(1.0, 0.0, 0.0)
           };
           helper.cross(self.normal).unit()
       }
   }

   impl Hittable for Plane {
       fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
           let denominator = ray.direction.dot(self.normal);
           if denominator.abs() < 1e-9 {
               return None;
           }
           let t = (self.point - ray.origin).dot(self.normal) / denominator;
           if t <= t_min || t >= t_max {
               return None;
           }
           let point = ray.at(t);
           let u_axis = self.u_axis();
           let v_axis = self.normal.cross(u_axis);
           let u = point.dot(u_axis).rem_euclid(1.0);
           let v = point.dot(v_axis).rem_euclid(1.0);
           Some(HitRecord::new(ray, t, point, self.normal, u, v))
       }
   }
   ```

   `normal` is normalised once in `Plane::new`; every plane is built through `Plane::new`, never
   through a struct literal. `u_axis` is never degenerate for a unit normal: when `normal.y.abs() <
   0.9` the x/z components have length at least 0.435, and otherwise the world x axis is used.
   Below the `Hittable` impl, add a `#[cfg(test)] mod tests` holding the plane test named in Tests.

2. `src/triangle.rs` (create) - header `//! Triangles.` and this production code exactly:

   ```rust
   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// A triangle built from its three vertices.
   pub struct Triangle {
       pub a: Vec3,
       pub b: Vec3,
       pub c: Vec3,
   }

   impl Triangle {
       /// Build a triangle from its three vertices.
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
           if determinant.abs() < 1e-9 {
               return None;
           }
           let inverse = 1.0 / determinant;
           let s = ray.origin - self.a;
           let u = inverse * s.dot(h);
           if u < 0.0 || u > 1.0 {
               return None;
           }
           let q = s.cross(edge1);
           let v = inverse * ray.direction.dot(q);
           if v < 0.0 || u + v > 1.0 {
               return None;
           }
           let t = inverse * edge2.dot(q);
           if t <= t_min || t >= t_max {
               return None;
           }
           let point = ray.at(t);
           let outward_normal = edge1.cross(edge2).unit();
           Some(HitRecord::new(ray, t, point, outward_normal, u, v))
       }
   }
   ```

   This is the unculled Möller-Trumbore form: `u` and `v` are the barycentric coordinates of the hit
   inside the triangle, and the outward normal follows the vertex winding `a -> b -> c`; `HitRecord::new`
   records the face side and flips the normal against the ray. Do not test `determinant < 0.0` (that
   would cull back faces). Below the `Hittable` impl, add a `#[cfg(test)] mod tests` holding the two
   triangle tests named in Tests.

3. `src/main.rs` - module list and imports:
   - After `mod hittable;` add `#[allow(dead_code)]` then `mod plane;`. The allow silences the warning
     about the unreferenced `Plane` when not building tests.
   - Remove the line `// Seeded randomness for the scattering and sampling the plans add.` and keep
     `#[allow(dead_code)] mod rng;` unchanged otherwise (carry-over from B1: code comments never
     mention plans).
   - After `mod sphere;` add `mod triangle;` so the order is `camera, hittable, plane, ray, rng, sphere, triangle, vec3`.
   - In the `use` block add `use triangle::Triangle;` after `use sphere::Sphere;`; do not import `Plane`,
     which the scene does not use.

4. `src/main.rs`, `fn scene()` - after the two `world.add` calls for the spheres, add exactly one
   triangle and nothing else:

   ```rust
   world.add(Box::new(Triangle::new(
       Vec3::new(-1.6, 0.2, -2.0),
       Vec3::new(1.6, 0.2, -2.0),
       Vec3::new(0.0, 1.6, -2.0),
   )));
   ```

   At `z = -2` these project to a base across the image just above mid-height and an apex near the
   top, behind the centre sphere, which occludes the middle of the base. Its normal is `(0, 0, 1)`, so
   normal colouring gives it the flat colour `(0.5, 0.5, 1)`, distinct from the sky gradient. It is
   above the ground sphere's surface at that depth (`y` about `-0.5`) and below the top-ray height
   (`y = 2` at `z = -2`), so both existing `src/main.rs` tests keep their result.

5. `src/vec3.rs` - delete the two lines `// For the triangle normals the geometry plan adds.` and
   `#[allow(dead_code)]` above `pub fn cross`, leaving the function unchanged (carry-over from B1: the
   triangle now uses `cross` in non-test code, so the allowance is obsolete and the comment names a
   plan).

6. `AGENT-INSTRUCTIONS/LOCAL/project.md` - load the `agent-instructions` skill first (edits under
   `AGENT-INSTRUCTIONS/` outside `PLANS/` are held otherwise), then add the two modules to the
   `Repository map:` `src/` line after `hittable.rs`: `plane.rs` (an infinite plane, its hit and its
   in-plane texture coordinates) and `triangle.rs` (three vertices, the Möller-Trumbore hit and
   barycentric texture coordinates). Keep every other file name and description on the line.

**Callers / wiring to update:**
- `src/main.rs:3-10` - module list gains `mod plane;` (allowed dead code) and `mod triangle;`; the
  `rng` plan comment is removed.
- `src/main.rs:14-18` - `use triangle::Triangle;`.
- `src/main.rs:32-37` - `scene()` adds the triangle above.
- `src/hittable.rs:60-71` - `HittableList::hit` needs no edit; both new shapes implement `Hittable`
  and are tested through the list order.
- `src/main.rs:24-30, 58-80` - `ray_colour`, `write_ppm` and `main` need no edit.
- No other file constructs `HitRecord` or calls a shape (verified across `src/`).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; `HitRecord` stays an in-memory value.

**Touched files:**
<!-- touched-files:start -->
- `src/plane.rs` - created: the `Plane` type, its `Hittable` hit, the in-plane axes and the (u, v) mapping, with a tests module.
- `src/triangle.rs` - created: the `Triangle` type, its unculled Möller-Trumbore `Hittable` hit and the barycentric (u, v), with a tests module.
- `src/main.rs` - changed: module declarations, the `Triangle` import, one triangle in `scene()`, and the removal of the plan-referencing `rng` comment.
- `src/vec3.rs` - changed: `Vec3::cross` loses its `#[allow(dead_code)]` and its plan-referencing comment.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: the repository map names `plane.rs` and `triangle.rs`.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded (domain invariants 1 and 3).
- Do not change `HitRecord`, `HitRecord::new`, the `Hittable` trait, `HittableList`, `ray_colour`,
  `render`, `write_ppm`, the output or the two spheres; the fixed scene gains exactly the one triangle
  above and no plane.
- Every shape builds its record through `HitRecord::new`; do not duplicate the face-side logic and do
  not add a second constructor.
- Do not add a material field, a `material` module or a `Material` import, and do not change
  `HitRecord`, `HitRecord::new` or `Sphere`; the six-argument contract holds until the release merge
  described in `done/B2r-release-merge-delta.md`.
- Do not add back-face culling, vertex winding correction, degenerate-triangle checks, zero-length
  normal checks or a second epsilon; the only threshold is the `1e-9` parallel test stated above.
- Do not add a per-shape branch in `main.rs` or a second intersection path; both shapes are hit only
  through `HittableList`.
- Code comments and docs never mention a plan or phase; remove the two carried-over comments exactly
  as stated and add no new plan reference.
- Do not touch `docs/`, `README.md`, `Cargo.toml` or another plan's files; the only file outside
  `src/` is the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md`.

**Tests:**
- New (3 functions, the REPO-RULES §3a cap; not a quota):
  - `src/plane.rs` - `a_ray_through_the_plane_hits_with_modulo_texture_coordinates`: `Plane::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0))` and `Ray::new(Vec3::new(-0.25, 0.75, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `Some`, `t` is about `1.0`, `point == Vec3::new(-0.25, 0.75, -1.0)`, `front_face` is `true`, `normal == Vec3::new(0.0, 0.0, 1.0)`, and `u` and `v` are each about `0.75` within `1e-9` (the negative `x` proves the modulo).
  - `src/triangle.rs` - `a_ray_through_the_triangle_records_barycentric_coordinates`: `Triangle::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 0.0, -1.0), Vec3::new(0.0, 1.0, -1.0))` and `Ray::new(Vec3::new(0.25, 0.25, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `Some`, `t` is about `1.0`, `point == Vec3::new(0.25, 0.25, -1.0)`, `u` and `v` are each about `0.25` within `1e-9`, `front_face` is `true`, and `normal == Vec3::new(0.0, 0.0, 1.0)`.
  - `src/triangle.rs` - `a_ray_inside_the_plane_but_outside_the_triangle_misses`: the same triangle and `Ray::new(Vec3::new(0.75, 0.75, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `None` because `u + v > 1`.
- Changed: none. Deleted: none. Budget: 3 new, 0 changed, 0 deleted.
- Fast gate: `~/.cargo/bin/cargo test plane`, `~/.cargo/bin/cargo test triangle`, then
  `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`,
  `~/.cargo/bin/cargo fmt --check`, `git diff --check`. `cargo` is not on `PATH`; call it from `~/.cargo/bin`.
- Conditional gates: rendered image - required, because `scene()` gained a triangle; agent generation -
  not affected, not run.
- Slow gate (>2 minutes): none; the 200x100 render finishes in seconds.

**User test (acceptance):**
- **Executor:** agent (all steps run from this worktree with the available tools).
- Rendered image:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/b2.ppm`.
  2. Convert it with a throwaway Python 3 script in `/tmp/opencode` (never committed or added to the
     repository, and reuse any P3-to-PNG converter already present there): parse the `P3` header and
     pixel integers and write an 8-bit RGB PNG (`IHDR`/`IDAT`/`IEND` chunks, each row prefixed with the
     zero filter byte, `zlib.compress` for the data, `zlib.crc32` for the chunk CRCs); run it as
     `python3 <script> /tmp/opencode/b2.ppm /tmp/opencode/b2.png`.
  3. Open `/tmp/opencode/b2.png` with the file-read image viewer. Expected: the same sky gradient and
     the same two spheres as B1, plus one flat pale periwinkle triangle behind the centre sphere, its
     base spanning the image just above mid-height and its apex near the top edge, with straight edges
     and a constant colour; the sphere stays in front of it and the centre pixel is still the sphere.
     No black, striped or garbled pixels.
- If the converter or viewer is unavailable, report it plainly instead of claiming the image looks
  right; do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/plane.rs` and `src/triangle.rs` exist, contain only the production types, constructors,
  `hit` implementations and private `u_axis` helper described above plus their `#[cfg(test)] mod
  tests` blocks, and both records come from `HitRecord::new`.
- [ ] A plane hit with a unit normal computes `t`, the point, the face side and modulo-1 (u, v); a
  triangle hit returns barycentric (u, v) and a normal from the winding, and a miss outside it returns
  `None`.
- [ ] `scene()` contains exactly the two spheres and the one triangle above, and `src/main.rs` keeps
  `ray_colour`, `render`, `write_ppm` and `main` unchanged.
- [ ] The two plan-referencing comments are gone from `src/main.rs` and `src/vec3.rs`, and `Vec3::cross`
  has no `#[allow(dead_code)]`.
- [ ] Both new shapes keep the six-argument `HitRecord::new` and hold no material, matching
  `done/B2r-release-merge-delta.md`; `HitRecord` and `Sphere` are unchanged.
- [ ] `the_center_pixel_shows_the_sphere_facing_the_camera` and `the_top_row_is_sky` still pass with no
  edit to `src/main.rs` tests.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 added, 0 changed, 0 deleted test
  functions.
- [ ] `docs/requirements.md` items 8, 9 and 10 are still accurate (no wording change is needed), no
  page or comment refers to a plan, and the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md`
  names `plane.rs` and `triangle.rs`.
- [ ] Safety commit on branch `plan-b`.
- [ ] Revision-bound verification receipt exists (base revision, tested head SHA, command results,
  omitted conditional gates with reasons, test-budget line); separate user acceptance was not required.
- [ ] On passing evidence: compress this file into `done/B2-planes-and-triangles.md` (frozen contract
  only) and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote B3 and detail it, unless a user gate
  or the end of the plan stops it.

**Exit:** the crate holds a plane and a triangle that record face side and (u, v) through
`HitRecord::new`, the fixed scene contains exactly one new triangle, the rendered image shows it, the
existing tests and gates stay green, and the repository map names both modules.
