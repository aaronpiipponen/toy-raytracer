## Phase B2 - Planes and triangles

**Status:** active.
**Depends on:** B1 (done; `phases/done/B1-face-side-and-texture-coordinates.md` freezes `HitRecord::new` as the one constructor)
and B2r (done; `phases/done/B2r-confirm-the-hit-record-shape.md` confirms this branch matches the shared design
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` minus the material parameter).
**Scope:** `src/plane.rs` holds an infinite plane and `src/triangle.rs` holds a triangle, each implementing
`Hittable` through the six-argument `HitRecord::new`; `src/main.rs` registers both modules and adds one triangle to the scene.
No bounding box, material, output or command-line change. The constructor material parameter arrives only at the
release merge (shared design merge rule), so neither shape takes, stores or passes a material in this phase.
**Gate level:** standard - two bounded shapes behind the existing `Hittable` trait, with the rendered
image as the visible proof; no data, credential or cross-package seam is touched.
**Simplicity statement:** the phase handles only a plane with a given point and normal and a
non-degenerate triangle in three dimensions. It deliberately does not normalise the stored plane
normal (the intersection ratio needs no unit normal, and the stored axes are unit), does not handle a
zero normal or a degenerate triangle, does not clamp barycentric coordinates, and does not add a box
test, a second constructor, or a scene plane. No legacy or defensive code is added or deleted.

**Current state (verified):**
- `src/hittable.rs:24` - `HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64) -> Self`
  is the one constructor; it records `front_face` and turns the outward normal against the ray.
- `src/hittable.rs:42-45` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> }`.
- `src/sphere.rs:19-45` - `Sphere` is the reference shape: it computes the outward normal and (u, v) at the
  hit point, then returns `HitRecord::new(...)`. New shapes copy this pattern exactly.
- `src/sphere.rs:8-17` - shape style: `pub` fields, `pub fn new(...)` storing them, one concept per module.
- `src/vec3.rs:17-37` - `Vec3::dot`, `Vec3::cross` (line 23, still `#[allow(dead_code)]` and unused),
  `length`, `unit`; operators `Add`, `Sub`, `Neg`, `Mul<f64>`, `Div<f64>` at lines 40-80.
- `src/vec3.rs:21` - the comment above `cross` refers to a plan; step 5 rewords it.
- `src/ray.rs:16-18` - `Ray::at(t)` and the public `origin`/`direction` fields the intersection maths uses.
- `src/main.rs:3-10` - module list (`camera`, `hittable`, `ray`, `rng`, `sphere`, `vec3`); line 6 carries a
  plan-referencing comment that step 5 rewords.
- `src/main.rs:32-37` - `scene()` adds the unit sphere at `(0.0, 0.0, -1.0)` and the ground sphere at
  `(0.0, -100.5, -1.0)`; the triangle added in step 4 sits clear of both, in the sky at the upper left.
- `src/main.rs:86-97` - render tests `the_center_pixel_shows_the_sphere_facing_the_camera` and
  `the_top_row_is_sky`; the added triangle reaches neither the centre pixel nor the top row, so both pass unchanged.
- `docs/requirements.md` items 8 and 9 - planes by hit position, triangles by barycentric coordinates,
  and a scene that can hold both; both statements become true in this phase.
- B2r (done) - a search for `HitRecord` under `src/` returns only `src/hittable.rs` and `src/sphere.rs`;
  the only struct literal sits inside `HitRecord::new` (`src/hittable.rs:31-38`). No material field or parameter
  exists on this branch, and none is added here.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` - the target shape and merge rule; the material
  parameter is release-merge work, and each later shape computes an outward normal plus (u, v) at the hit point,
  then calls the constructor.
- `phases/done/B1-face-side-and-texture-coordinates.md` and `phases/done/B2r-confirm-the-hit-record-shape.md` -
  the frozen record, its one constructor, and the B1 carry-overs into this phase.
- `src/sphere.rs` - whole file; the shape pattern, module header and test style to copy.
- `src/hittable.rs` - `HitRecord::new` signature and the `Hittable` trait; both new shapes end by calling it.
- `src/vec3.rs`, `src/ray.rs` - `dot`, `cross`, `unit`, `rem_euclid` is `f64` method, `Ray::at`; check exact names.
- `src/main.rs` - module list, imports and `scene()`; the only wiring points this phase adds.
- `docs/requirements.md` items 8 and 9 - the target behaviour.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - fast gate and the rendered-image command for the current no-CLI main.

**Build plan:**

1. `src/plane.rs` (created):

   ```rust
   //! Infinite planes.

   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   pub struct Plane {
       pub point: Vec3,
       pub normal: Vec3,
       pub u_axis: Vec3,
       pub v_axis: Vec3,
   }

   impl Plane {
       pub fn new(point: Vec3, normal: Vec3) -> Self {
           let axis = if normal.x.abs() <= normal.y.abs() && normal.x.abs() <= normal.z.abs() {
               Vec3::new(1.0, 0.0, 0.0)
           } else if normal.y.abs() <= normal.z.abs() {
               Vec3::new(0.0, 1.0, 0.0)
           } else {
               Vec3::new(0.0, 0.0, 1.0)
           };
           let u_axis = normal.cross(axis).unit();
           let v_axis = normal.cross(u_axis).unit();
           Plane { point, normal, u_axis, v_axis }
       }
   }

   impl Hittable for Plane {
       fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
           let denominator = ray.direction.dot(self.normal);
           if denominator == 0.0 {
               return None;
           }
           let t = (self.point - ray.origin).dot(self.normal) / denominator;
           if t <= t_min || t >= t_max {
               return None;
           }
           let point = ray.at(t);
           let rel = point - self.point;
           let u = rel.dot(self.u_axis).rem_euclid(1.0);
           let v = rel.dot(self.v_axis).rem_euclid(1.0);
           Some(HitRecord::new(ray, t, point, self.normal, u, v))
       }
   }
   ```

   No scene object is a plane yet, so step 4 puts `#[allow(dead_code)]` on the `plane` module declaration
   in `src/main.rs`, the same placement the `rng` module uses. `Plane::new` takes the
   normal as given and the axes come from the smallest-|component| world axis, with ties resolved toward
   x, then y, exactly as written. The parallel-ray case is the denominator test only; no epsilon comparison.

2. `src/triangle.rs` (created):

   ```rust
   //! Triangles.

   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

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
           let pvec = ray.direction.cross(edge2);
           let det = edge1.dot(pvec);
           if det == 0.0 {
               return None;
           }
           let inv_det = 1.0 / det;
           let tvec = ray.origin - self.v0;
           let u = tvec.dot(pvec) * inv_det;
           if u < 0.0 || u > 1.0 {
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
           let outward_normal = edge1.cross(edge2).unit();
           Some(HitRecord::new(ray, t, ray.at(t), outward_normal, u, v))
       }
   }
   ```

   This is the Möller-Trumbore test; the stored (u, v) are the two barycentric coordinates, `u` measured
   toward `v1` and `v` toward `v2`, so the hit at `v0` carries (0, 0). The outward normal follows the
   winding: a ray meeting the front of the winding sees `front_face == true`.

3. Tests in each new module's `mod tests`, exactly as named under `Tests`; no existing test changes.

4. `src/main.rs` wiring:
   - Module list: add `#[allow(dead_code)] mod plane;` after `mod hittable;` and `mod triangle;` after `mod sphere;`
     (alphabetical, matching the existing order; the attribute matches the `rng` module's).
   - Imports: add `use plane::Plane;` is **not** added (no plane enters the scene yet); add
     `use triangle::Triangle;` beside `use sphere::Sphere;`.
   - `scene()`: after the two spheres, add
     `world.add(Box::new(Triangle::new(Vec3::new(-2.7, 0.6, -3.0), Vec3::new(-1.8, 0.6, -3.0), Vec3::new(-2.25, 1.3, -3.0))));`
     The winding gives an outward normal toward the camera (+z), clear of both spheres and below the top row.

5. Carry-overs from B1 (tiny comment rewords, no behaviour, no tests):
   - `src/vec3.rs:21`: replace `// For the triangle normals the geometry plan adds.` with
     `// The cross product is perpendicular to both operands.` and drop the now-unneeded
     `#[allow(dead_code)]` on `cross` (step 2 uses it).
   - `src/main.rs:6`: replace `// Seeded randomness for the scattering and sampling the plans add.` with
     `// Seeded randomness.`

6. `docs/` - no page changes. `docs/requirements.md` items 8 and 9 already state this behaviour and no
   module besides the two new shapes appears, so `README.md` and the repository map stay accurate.

**Callers / wiring to update:**
- `src/main.rs` module list and imports (step 4) - the only registration the new modules need.
- `src/main.rs:32-37` `scene()` - gains the triangle; `ray_colour` and `render` need no edit.
- `src/hittable.rs` `HittableList::hit` - copies whole records and picks the nearest; no edit.
- No other file names `Plane` or `Triangle` (both are new).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; hits remain in-memory values.

**Touched files:**
<!-- touched-files:start -->
- `src/plane.rs` - created: `Plane` with a point, a normal and two in-plane axes; `Hittable` returns hits with (u, v) modulo 1
- `src/triangle.rs` - created: `Triangle` with three vertices; Möller-Trumbore hit with barycentric (u, v)
- `src/main.rs` - changed: registers the `plane` and `triangle` modules, imports `Triangle`, adds one triangle to `scene()`, rewords the line-6 comment (B1 carry-over)
- `src/vec3.rs` - changed: rewords the `cross` comment (B1 carry-over) and drops its `#[allow(dead_code)]`
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add any dependency to `Cargo.toml` and do not use `unsafe` (domain invariants 1 and 3).
- Do not build a `HitRecord` by struct literal; both shapes call `HitRecord::new` (B1 frozen contract).
- Do not add a `material` field or parameter to `HitRecord`, `Plane` or `Triangle` on this branch. The shared
  design assigns the material parameter to the release merge.
- Do not add a `bounding_box` method, an `Aabb` type or any box test; that is B3.
- Do not put a plane in the scene, and do not change the two spheres, the camera, `ray_colour` or the output.
- Do not add epsilon comparisons, clamped barycentric coordinates, or a degenerate-input branch.
- Do not add plan or phase references in code comments.
- Do not touch `docs/`, `README.md`, `Cargo.toml` or another plan's files.

**Tests:**
- New (3 functions, the REPO-RULES §3a maximum):
  - `src/plane.rs` `a_ray_hitting_the_plane_front_carries_modulo_texture_coordinates`: plane
    `Plane::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 1.0))`, ray
    `Ray::new(Vec3::new(0.25, 1.5, 0.0), Vec3::new(0.0, 0.0, -1.0))`; hit is `Some`, `t` about 2.0,
    `front_face` true, `normal == Vec3::new(0.0, 0.0, 1.0)`, `u` about 0.5 and `v` about 0.75, each within `1e-9`.
  - `src/plane.rs` `a_ray_parallel_to_the_plane_misses`: same plane, ray
    `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0))`; hit is `None`.
  - `src/triangle.rs` `a_ray_through_the_triangle_carries_barycentric_texture_coordinates`: triangle
    `Triangle::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(2.0, 0.0, -2.0), Vec3::new(0.0, 2.0, -2.0))`; ray
    `Ray::new(Vec3::new(0.5, 0.5, 0.0), Vec3::new(0.0, 0.0, -1.0))` hits with `t` about 2.0, `u` and `v`
    each about 0.25 within `1e-9`, `front_face` true and `normal == Vec3::new(0.0, 0.0, 1.0)`; a second ray
    `Ray::new(Vec3::new(1.5, 1.5, 0.0), Vec3::new(0.0, 0.0, -1.0))` aimed outside the hypotenuse misses (`None`).
- Changed: none. Deleted: none.
- Fast gate: `cargo test`, then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image, because `scene()` gains a visible object. Render the current
  no-command-line program with `cargo run --release > /tmp/opencode/render-b2.ppm` and confirm the
  triangle shows in the sky at the upper left and the rest of the image is unchanged in kind (sphere and
  ground sphere as before). Agent-generation gate: none.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- Run the rendered-image command above. In the 200 by 100 PPM, pixel column 62, row 33 from the top
  (0-based) aims through the triangle interior and must be `127 127 255`, the normal colour of a
  +z-facing surface; the triangle region spans roughly columns 55 to 70 and rows 28 to 40 in the sky,
  clear of both spheres. The three named tests prove the plane and triangle maths; this render proves
  the scene wiring.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Plane::hit` returns `None` for a parallel ray and otherwise a record through `HitRecord::new` with (u, v) modulo 1 along the stored axes.
- [ ] `Triangle::hit` accepts interior rays with barycentric (u, v), rejects exterior and out-of-range rays, and takes its outward normal from the winding.
- [ ] `scene()` holds the triangle from step 4 and the rendered image shows it in the upper-left sky.
- [ ] The two B1 carry-over comments are reworded and `cross` carries no `#[allow(dead_code)]`.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added, 0 changed, 0 deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate pass; no slow gate applies.
- [ ] No `docs/` page needed a change; `docs/requirements.md` items 8 and 9 are accurate.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists.
- [ ] On passing evidence: compress this file into `phases/done/B2-planes-and-triangles.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.

**Exit:** the scene holds a plane-capable module and a visible triangle, every hit from either shape
records its face side and (u, v), and all gates are green.
