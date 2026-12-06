## Phase B2 - Planes and triangles

**Status:** active.
**Depends on:** B1 (`done/B1-face-side-and-texture-coordinates.md`): `HitRecord` carries `t`,
`point`, `normal`, `front_face`, `u`, `v`, and `HitRecord::new(ray, t, point, outward_normal, u, v)`
is its only constructor.
**Scope:** add `src/plane.rs` (a point and a normal; the hit point's `(u, v)` along two in-plane
axes, modulo 1) and `src/triangle.rs` (three vertices; Möller-Trumbore hit; `(u, v)` barycentric),
and add one triangle to the scene in `src/main.rs`. No material, bounding box, sampling, output or
command-line change.
**Gate level:** standard - two new self-contained shape modules and one scene literal change in an
image renderer, with no durable state, configuration, security or data-access seam; targeted tests,
the fast gate and the rendered-image gate are enough.
**Simplicity statement:** the phase handles the two shapes only. It does not cull back faces (the
record already turns the normal against the ray), does not add a plane to the fixed scene, and does
not handle a zero-area triangle, a ray parallel to a plane, or a zero-length plane normal beyond the
one determinant/denominator guard each shape needs. It does not validate or clamp `(u, v)` beyond
`rem_euclid(1.0)`, does not normalise the ray direction, and adds no second way to build a
`HitRecord`. No legacy or defensive code is added or deleted beyond removing the obsolete
`dead_code` allowance on `Vec3::cross`.

**Current state (verified):**
- `src/hittable.rs:8-20` - `#[derive(Clone, Copy, Debug)] pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub front_face: bool, pub u: f64, pub v: f64 }`; `point`, `front_face`, `u` and `v` carry `#[allow(dead_code)]` because only tests read them.
- `src/hittable.rs:22-40` - `impl HitRecord { pub fn new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64) -> Self }` sets `front_face` from `ray.direction.dot(outward_normal) < 0.0` and flips the normal for a back-face hit.
- `src/hittable.rs:42-45` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }`; unchanged by this phase.
- `src/hittable.rs:47-70` - `pub struct HittableList { pub objects: Vec<Box<dyn Hittable>> }` with `add` and a `hit` that keeps the nearest record.
- `src/sphere.rs:20-46` - the only other `Hittable`: `Sphere::hit` selects a root and calls `HitRecord::new(ray, t, point, outward_normal, u, v)`. It is the model for both new shapes.
- `src/main.rs:3-10` - module list: `camera`, `hittable`, `ray`, `#[allow(dead_code)] mod rng`, `sphere`, `vec3`. New modules are declared here.
- `src/main.rs:23-30` - `ray_colour` colours `(hit.normal + Vec3::new(1.0, 1.0, 1.0)) * 0.5`; it already works with any new `Hittable`.
- `src/main.rs:32-37` - `scene()` adds the centre sphere at `(0.0, 0.0, -1.0)` radius `0.5` and the ground sphere at `(0.0, -100.5, -1.0)` radius `100.0`, in that order.
- `src/main.rs:39-52` - `render` maps `u = column / (width - 1)` and `v = row / (height - 1)` into `Camera::ray`; the output row for `v` runs from the top (`for row in (0..height).rev()`).
- `src/main.rs:82-98` - `the_center_pixel_shows_the_sphere_facing_the_camera` (centre pixel `z > 0.9`) and `the_top_row_is_sky` (first pixel `z > x`); both stay unchanged.
- `src/camera.rs:15-21` - the viewport is `width = aspect * 2`, `height = 2`, at the origin looking down `-z`; at `z = -1.5` the visible span is `x` and `y` in `-3..=3` and `-1.5..=1.5`.
- `src/vec3.rs:21-29` - `pub fn cross(self, other: Vec3) -> Vec3` carries `// For the triangle normals the geometry plan adds.` and `#[allow(dead_code)]`; this phase is its first use.
- `src/vec3.rs:17-19,54-66,75-80` - `dot`, `Neg`, `Mul<f64>` and `Div<f64>`, used by both shapes.
- `docs/requirements.md:23-30` - items 7 and 8 (face side, `(u, v)` per shape) and items 9 and 10 (planes, triangles, bounding boxes) state the target; item 10 is B3.

**Read first (do not invent):**
- `src/hittable.rs` - whole file; the record constructor and the `Hittable` trait are the contract both shapes implement.
- `src/sphere.rs` - whole file; the shape layout, the `HitRecord::new` call and the test module shape.
- `src/main.rs` - module list, `scene`, `render` and the two tests.
- `src/vec3.rs` - `cross`, `dot`, `unit`, `length` and the operator impls.
- `src/ray.rs` - `Ray { origin, direction }` and `Ray::at`; directions are not normalised.
- `src/camera.rs` - the viewport geometry used to place the scene triangle.
- `docs/requirements.md` items 7 to 9 - the behaviour this phase makes real.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate command.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the new module headers, doc comments and test names.

**Build plan:**
1. `src/plane.rs` (create) - header `//! Planes.`; imports
   `use crate::hittable::{HitRecord, Hittable};`, `use crate::ray::Ray;`, `use crate::vec3::Vec3;`.
   Contents:

   ```rust
   /// An infinite plane through a point with a normal.
   pub struct Plane {
       pub point: Vec3,
       pub normal: Vec3,
   }

   impl Plane {
       /// Build a plane through a point with a normal.
       pub fn new(point: Vec3, normal: Vec3) -> Self {
           Plane { point, normal }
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
           let outward_normal = self.normal.unit();
           let (axis_u, axis_v) = tangent_axes(outward_normal);
           let offset = point - self.point;
           let u = offset.dot(axis_u).rem_euclid(1.0);
           let v = offset.dot(axis_v).rem_euclid(1.0);
           Some(HitRecord::new(ray, t, point, outward_normal, u, v))
       }
   }

   fn tangent_axes(normal: Vec3) -> (Vec3, Vec3) {
       let helper = if normal.x.abs() > 0.9 {
           Vec3::new(0.0, 1.0, 0.0)
       } else {
           Vec3::new(1.0, 0.0, 0.0)
       };
       let axis_u = normal.cross(helper).unit();
       let axis_v = normal.cross(axis_u);
       (axis_u, axis_v)
   }
   ```

   `tangent_axes` takes the unit normal and returns two perpendicular unit axes in the plane.
   The texture coordinates come from the hit offset along those axes, wrapped into `0..1`.

2. `src/triangle.rs` (create) - header `//! Triangles.`; the same three imports. Contents:

   ```rust
   /// A triangle with three vertices.
   pub struct Triangle {
       pub a: Vec3,
       pub b: Vec3,
       pub c: Vec3,
   }

   impl Triangle {
       /// Build a triangle from three vertices.
       pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Self {
           Triangle { a, b, c }
       }
   }

   impl Hittable for Triangle {
       fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
           let edge1 = self.b - self.a;
           let edge2 = self.c - self.a;
           let pvec = ray.direction.cross(edge2);
           let det = edge1.dot(pvec);
           if det.abs() < 1e-9 {
               return None;
           }
           let inv_det = 1.0 / det;
           let tvec = ray.origin - self.a;
           let u = tvec.dot(pvec) * inv_det;
           if !(0.0..=1.0).contains(&u) {
               return None;
           }
           let qvec = tvec.cross(edge1);
           let v = ray.direction.dot(qvec) * inv_det;
           if v < 0.0 || u + v > 1.0 {
               return None;
           }
           let t = edge2.dot(qvec) * inv_det;
           if t <= t_min || t >= t_max {
               return None;
           }
           let point = ray.at(t);
           let outward_normal = edge1.cross(edge2).unit();
           Some(HitRecord::new(ray, t, point, outward_normal, u, v))
       }
   }
   ```

   `u` and `v` are the Möller-Trumbore barycentric coordinates of the hit in the basis
   `(b - a, c - a)`; the normal follows the vertex winding.

3. `src/vec3.rs:21-22` - delete the line `// For the triangle normals the geometry plan adds.` and
   the `#[allow(dead_code)]` line directly above `pub fn cross`, leaving the function unchanged.

4. `src/main.rs:3-10` - declare the modules and import the triangle:
   - insert `// A plane is a scene object. The fixed scene holds one triangle.`,
     `#[allow(dead_code)]` and `mod plane;` between `mod hittable;` and `mod ray;`;
   - insert `mod triangle;` between `mod sphere;` and `mod vec3;`;
   - add `use triangle::Triangle;` after `use sphere::Sphere;`.
   The plane module has no non-test caller, so its `#[allow(dead_code)]` keeps
   `cargo clippy -- -D warnings` clean, matching the existing allowance on `mod rng`.

5. `src/main.rs:32-37`, `scene()` - after the two `world.add(...)` sphere lines, add the triangle in
   the upper-right of the view. Keep the existing two lines and their order:

   ```rust
   world.add(Box::new(Triangle::new(
       Vec3::new(1.0, -0.3, -1.5),
       Vec3::new(1.8, -0.3, -1.5),
       Vec3::new(1.4, 0.6, -1.5),
   )));
   ```

   The triangle plane sits at `z = -1.5`, outside the centre sphere's silhouette and above the
   ground sphere, so it renders as a flat triangle without hiding the existing objects.

6. `AGENT-INSTRUCTIONS/LOCAL/project.md` - load the `agent-instructions` skill first (edits under
   `AGENT-INSTRUCTIONS/` outside `PLANS/` are held otherwise), then add the two modules to the
   repository map's `src/` line: `plane.rs` (an infinite plane with a point and a normal) and
   `triangle.rs` (three vertices and Möller-Trumbore). Keep the rest of the line unchanged.

7. `docs/` - no page changes. `docs/requirements.md` items 7, 8 and 9 already state the target
   behaviour and nothing in them becomes wrong; `README.md` stays accurate.

**Callers / wiring to update:**
- `src/main.rs:3-10` - two new `mod` declarations and one `use triangle::Triangle;`.
- `src/main.rs:32-37` - `scene()` gains the one triangle object; `ray_colour`, `render`,
  `write_ppm` and `main` need no edit because they work through `dyn Hittable`.
- `src/hittable.rs` - no edit: both shapes call the existing `HitRecord::new`.
- `src/vec3.rs` - only the obsolete `dead_code` allowance and its plan-referencing comment are removed.
- No other file reads or builds a shape (grep `Hittable`, `Sphere::new` and `ray_colour` across `src/`).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record. The triangle vertices
  are scene literals in `scene()`.
- Retained records and their named consumer/owner: none. `HitRecord` stays an in-memory value and
  nothing is logged, stored or hashed.

**Touched files:**
<!-- touched-files:start -->
- `src/plane.rs` - created: `Plane` with a point and a normal, the ray-plane hit and the two in-plane texture axes, with its tests module.
- `src/triangle.rs` - created: `Triangle` with three vertices, the Möller-Trumbore hit and barycentric `(u, v)`, with its tests module.
- `src/vec3.rs` - changed: the `dead_code` allowance and plan-referencing comment on `Vec3::cross` are removed.
- `src/main.rs` - changed: `mod plane` (allowed dead code), `mod triangle`, the `Triangle` import and one triangle added to `scene()`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: the repository map names `plane.rs` and `triangle.rs`.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add a dependency to `Cargo.toml`, use `unsafe`, or make rendering multithreaded (domain invariants 1 and 3).
- Do not add a second way to build a `HitRecord`: both shapes call `HitRecord::new` and write no struct literal.
- Do not change the `Hittable` trait, `HittableList`, `Sphere`, `ray_colour`, `render`, `write_ppm`, the camera or the sky gradient, and do not change the two existing sphere objects or their order.
- Do not add a plane to the fixed scene; the scene gains exactly one triangle.
- Do not add materials, a bounding box, sampling, a command line, PNG output or progress output; later phases own those.
- Do not clamp, wrap or normalise `(u, v)` beyond `rem_euclid(1.0)`, do not normalise the ray direction, and add no zero-area-triangle recovery, ray-in-plane recovery or near-zero epsilon beyond the two guards written above.
- Do not add plan or phase references to code, comments or docs; remove the existing one on `Vec3::cross`.
- Do not touch `docs/`, `README.md`, `Cargo.toml` or another plan's files.

**Tests:**
- New (3 functions, the REPO-RULES §3a cap, not a quota) in the new modules' `#[cfg(test)] mod tests` with `use super::*;`:
  - `src/plane.rs` - `a_ray_hits_the_plane_with_texture_coordinates`: plane
    `Plane::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0))`, ray
    `Ray::new(Vec3::new(0.5, 0.25, 2.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `Some`, `t` is
    about `2.0`, `normal == Vec3::new(0.0, 0.0, 1.0)`, `front_face` is `true`, `u` is about `0.25`
    and `v` is about `0.5`, each within `1e-9`.
  - `src/triangle.rs` - `a_ray_hits_the_triangle_with_barycentric_coordinates`: triangle
    `Triangle::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 0.0, -1.0), Vec3::new(0.0, 1.0, -1.0))`,
    ray `Ray::new(Vec3::new(0.25, 0.25, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `Some`, `t`
    is about `1.0`, `normal == Vec3::new(0.0, 0.0, 1.0)`, `front_face` is `true`, `u` is about `0.25`
    and `v` is about `0.25`, each within `1e-9`.
  - `src/triangle.rs` - `a_ray_outside_the_triangle_misses`: the same triangle, ray
    `Ray::new(Vec3::new(0.75, 0.75, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `None`.
- Changed: none. `src/main.rs` `the_center_pixel_shows_the_sphere_facing_the_camera` and
  `the_top_row_is_sky` pass unchanged because the triangle does not cover the centre pixel or the
  first pixel of the top row.
- Deleted: none.
- Fast gate: `~/.cargo/bin/cargo test plane`, `~/.cargo/bin/cargo test triangle`,
  `~/.cargo/bin/cargo test`, then `~/.cargo/bin/cargo build`,
  `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`,
  `git diff --check`.
- Conditional gates: rendered image - required, because the scene changed and a triangle must be
  visible; agent generation - not affected, not run.
- Slow gate (>2 minutes): none; the default 200 by 100 render finishes in seconds.

**User test (acceptance):**
- **Executor:** agent (all steps run from this worktree with the available tools).
- Rendered image:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/render-b2.ppm`.
  2. Convert it for viewing with a throwaway stdlib script in `/tmp/opencode` (never committed or
     added to the repository): a `P3` parser plus `zlib`/`struct` that writes an 8-bit RGB PNG
     (`IHDR`/`IDAT`/`IEND`, each row prefixed by a zero filter byte, CRC via `zlib.crc32`). Run
     `python3 /tmp/opencode/ppm2png.py /tmp/opencode/render-b2.ppm /tmp/opencode/render-b2.png` and
     open the PNG with the image viewer.
  3. Expected picture: the centre sphere and the ground look as before, the sky gradient fills the
     background, and a flat triangle in the normal colour `(127, 127, 255)` appears in the upper
     right, roughly columns 133 to 159 and rows 30 to 59 of the 200 by 100 image, with straight
     edges. Nothing covers the centre sphere, the top-left pixel or the whole frame.
- If the converter or viewer is unavailable, report the failure instead of claiming the image looks
  right, and do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `src/plane.rs` and `src/triangle.rs` exist with only the structs, constructors, `hit` impls and the `tangent_axes` helper, and every record they return is built by `HitRecord::new`.
- [ ] `Plane::hit` records `(u, v)` from the hit offset along two in-plane axes, wrapped into `0..1`, and misses a ray parallel to the plane.
- [ ] `Triangle::hit` uses Möller-Trumbore, records barycentric `(u, v)`, and misses a ray outside the three edges.
- [ ] `scene()` adds the one triangle and the two existing sphere objects are unchanged; both `src/main.rs` tests pass without edits.
- [ ] The rendered image shows the triangle in the expected upper-right area, with the sphere, ground and sky otherwise as before.
- [ ] `Vec3::cross` no longer carries `#[allow(dead_code)]` or a comment that names a plan.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added, 0 changed, 0 deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate from `AGENT-INSTRUCTIONS/LOCAL/gates.md` pass; no slow gate applies.
- [ ] `docs/requirements.md` items 7 to 9 remain accurate, no `docs/` page needs a change, `README.md` is accurate, `AGENT-INSTRUCTIONS/LOCAL/project.md` names the two new modules, and no page or code comment this phase writes or edits refers to a plan.
- [ ] Safety commit on branch `plan-b`.
- [ ] Revision-bound verification receipt exists; user test evidence is the render check above.
- [ ] On passing evidence: compress this file into `done/B2-planes-and-triangles.md` (frozen contract only) and flip the `full-plan.md` B2 row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote the next phase and detail it, unless a user gate or the end of the plan stops it.

**Exit:** a ray can hit an infinite plane or a triangle through the `Hittable` trait, both record the face side and `(u, v)`, the scene contains one visible triangle, and all gates are green.
