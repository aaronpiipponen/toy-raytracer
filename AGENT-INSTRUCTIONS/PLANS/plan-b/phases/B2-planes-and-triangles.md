## Phase B2 - Planes and triangles

**Status:** active.
**Depends on:** B1 (done, `phases/done/B1-face-side-and-texture-coordinates.md`): `HitRecord::new` is the only constructor and sets the face side and the ray-facing normal.
**Scope:** two new shape modules, `src/plane.rs` and `src/triangle.rs`, each implementing `Hittable` through `HitRecord::new`; the fixed scene in `src/main.rs` gains one triangle; two carry-over comment fixes from B1. No material, bounds, output, command-line or camera change.
**Gate level:** standard - two bounded new shapes behind the existing trait, plus one scene addition whose rendered image must change in exactly the triangle's pixels; no data, credential or cross-package seam is touched.
**Simplicity statement:** the phase handles only a plane with a non-zero normal and a non-degenerate triangle. A ray parallel to a plane or to a triangle's plane, and a hit outside the triangle, return `None`. No epsilon beyond the named `1e-12` determinant test, no back-face culling, no second constructor, no stored axes on the plane, and no bounding volume. The plane is not added to the scene, so its module declaration carries `#[allow(dead_code)]`, mirroring `rng`, until later scene work uses it.

**Current state (verified):**
- `src/hittable.rs:42-45` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }` (unchanged by this phase).
- `src/hittable.rs:24` - `HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64)` sets `front_face` and turns the normal against the ray. Every shape calls it.
- `src/sphere.rs:20-44` - the one existing shape; the pattern the new modules follow, including its `mod tests`.
- `src/vec3.rs:17-19` - `Vec3::dot(self, other: Vec3) -> f64`; `src/vec3.rs:23-29` - `Vec3::cross`, currently `#[allow(dead_code)]` and used by nothing; `src/vec3.rs:35-37` - `Vec3::unit`.
- `src/ray.rs:16-18` - `Ray::at(t)`. `Ray.direction` is not normalised; the formulas below use it as given, as `Sphere::hit` does.
- `src/main.rs:3-10` - module declarations in alphabetical order (`camera`, `hittable`, `ray`, `rng`, `sphere`, `vec3`); `src/main.rs:32-37` - `scene()` adds two spheres to a `HittableList`.
- B1 carry-overs, recorded in `phases/done/B1-face-side-and-texture-coordinates.md`: `src/main.rs:6` and `src/vec3.rs:21` carry comments that refer to plans. This phase fixes both while it edits those files.

**Read first (do not invent):**
- `src/hittable.rs` - whole file; `HitRecord::new` is the contract both shapes build through.
- `src/sphere.rs` - whole file; module shape, `hit` body and test style to mirror.
- `src/vec3.rs` - `dot`, `cross`, `unit` and the arithmetic operators the formulas use.
- `src/ray.rs` - whole file.
- `src/main.rs` - module list, `scene()` and `ray_colour` (reads `hit.normal` only).
- `docs/requirements.md` items 7 to 9 - the target behaviour: planes by a point and a normal with (u, v) along two in-plane axes modulo 1, triangles by three vertices with barycentric (u, v).
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - fast gate and the rendered-image gate.

**Build plan:**

1. Create `src/plane.rs`:

   ```rust
   //! Infinite planes.

   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   pub struct Plane {
       pub point: Vec3,
       pub normal: Vec3,
   }

   impl Plane {
       pub fn new(point: Vec3, normal: Vec3) -> Self {
           Plane { point, normal }
       }
   }

   impl Hittable for Plane {
       fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
           let outward_normal = self.normal.unit();
           let denom = ray.direction.dot(outward_normal);
           if denom.abs() < 1e-12 {
               return None;
           }
           let t = (self.point - ray.origin).dot(outward_normal) / denom;
           if t <= t_min || t >= t_max {
               return None;
           }
           let point = ray.at(t);
           let helper = if outward_normal.y.abs() < 0.9 {
               Vec3::new(0.0, 1.0, 0.0)
           } else {
               Vec3::new(1.0, 0.0, 0.0)
           };
           let u_axis = helper.cross(outward_normal).unit();
           let v_axis = outward_normal.cross(u_axis).unit();
           let relative = point - self.point;
           let u = relative.dot(u_axis).rem_euclid(1.0);
           let v = relative.dot(v_axis).rem_euclid(1.0);
           Some(HitRecord::new(ray, t, point, outward_normal, u, v))
       }
   }
   ```

   The stored normal need not be unit length; `hit` works with `self.normal.unit()`. The two in-plane axes are derived in `hit` from that unit normal and the named helper rule, and are not stored. The scene does not hold a plane in this phase, so step 3 puts `#[allow(dead_code)]` on the `mod plane;` declaration, exactly as `src/main.rs:7` does for `mod rng;`; that module-level allowance covers the struct and `Plane::new` in the non-test build. No other allowance.

2. Create `src/triangle.rs` (Möller-Trumbore, double-sided):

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
           if det.abs() < 1e-12 {
               return None;
           }
           let inv_det = 1.0 / det;
           let tvec = ray.origin - self.v0;
           let bary_u = tvec.dot(pvec) * inv_det;
           if !(0.0..=1.0).contains(&bary_u) {
               return None;
           }
           let qvec = tvec.cross(edge1);
           let bary_v = ray.direction.dot(qvec) * inv_det;
           if bary_v < 0.0 || bary_u + bary_v > 1.0 {
               return None;
           }
           let t = edge2.dot(qvec) * inv_det;
           if t <= t_min || t >= t_max {
               return None;
           }
           let point = ray.at(t);
           let outward_normal = edge1.cross(edge2).unit();
           Some(HitRecord::new(ray, t, point, outward_normal, bary_u, bary_v))
       }
   }
   ```

   Negative `det` is a hit from the back face, not a miss: there is no culling, and `HitRecord::new` records the back face and turns the normal against the ray. The stored texture coordinates are `(bary_u, bary_v)`, the barycentric coordinates of the hit point with weights on `v1` and `v2`.

3. `src/main.rs` - declare the modules in the existing alphabetical list: add `#[allow(dead_code)]` on its own line followed by `mod plane;` after `mod hittable;` (the allowance mirrors `mod rng;` at `src/main.rs:7-8` and covers `Plane::new` in the non-test build), and add `mod triangle;` after `mod sphere;`. Add `use triangle::Triangle;` beside the other `use` lines. In `scene()`, after the two spheres, add exactly:

   ```rust
   world.add(Box::new(Triangle::new(
       Vec3::new(0.3, -0.5, -2.0),
       Vec3::new(1.3, -0.5, -2.0),
       Vec3::new(0.8, 0.5, -2.0),
   )));
   ```

   No plane enters the scene in this phase. Carry-over: reword the comment at `src/main.rs:6` from `// Seeded randomness for the scattering and sampling the plans add.` to `// Seeded randomness for scattering and sampling.`

4. `src/vec3.rs` - carry-over: reword the comment at line 21 from `// For the triangle normals the geometry plan adds.` to `// Triangle normals use this cross product.`, and delete the `#[allow(dead_code)]` line above `cross`, which the triangle now uses in production code.

5. Tests in the new modules' `mod tests`, exactly the three named under Tests. Nothing else changes in `src/sphere.rs`, `src/hittable.rs` or `src/camera.rs`.

6. `AGENT-INSTRUCTIONS/LOCAL/project.md` - add `plane.rs` (infinite planes) and `triangle.rs` (triangles) to the `src/` repository-map list, beside `sphere.rs`, and delete the `material.rs` entry from that same list (no such file exists in `src/`; verified by listing the directory). No `docs/` page changes: `docs/requirements.md` items 8 and 9 already state this behaviour, and `README.md` names no modules.

**Callers / wiring to update:**
- `src/main.rs` `scene()` - gains the triangle above; `ray_colour` and `render` need no edit.
- `src/hittable.rs` `HittableList::hit` - no edit; it tests every object through the trait.
- `Vec3::cross` - gains its first production caller (`src/triangle.rs`, and `src/plane.rs`); its `#[allow(dead_code)]` goes (step 4).
- No other file names `Plane` or `Triangle` (verified by grep across `src/`).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; shapes are in-memory values.

**Touched files:**
<!-- touched-files:start -->
- `src/plane.rs` - created: `Plane` (a point and a normal), its `Hittable` impl with (u, v) along two derived in-plane axes modulo 1, and one test
- `src/triangle.rs` - created: `Triangle` (three vertices), its Möller-Trumbore `Hittable` impl with barycentric (u, v), and two tests
- `src/main.rs` - changed: module declarations and import for the new shapes, one triangle in `scene()`, and the line-6 carry-over comment reworded
- `src/vec3.rs` - changed: line-21 carry-over comment reworded and `cross`'s `#[allow(dead_code)]` removed
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: repository map lists `plane.rs` and `triangle.rs`
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add any dependency to `Cargo.toml` and do not use `unsafe` (domain invariants 1 and 3).
- Build every record through `HitRecord::new`; do not add a struct literal, a second constructor or a setter on either shape.
- Do not change the `Hittable` trait, `Sphere`, `HittableList`, `ray_colour`, `render`, the camera or the output format.
- Do not add a plane to the scene, a bounding box, a material or back-face culling. A triangle hit from behind is a back-face hit, not a miss.
- Do not store in-plane axes on `Plane` and do not add fields beyond `point` and `normal` there or `v0`, `v1`, `v2` on `Triangle`.
- Do not add plan or phase references in code comments, and do not touch `docs/` or `README.md`.

**Tests:**
- New (3 functions):
  - `src/plane.rs` `a_ray_hitting_the_plane_records_texture_coordinates_along_its_axes_modulo_one`: `Plane::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 1.0))`, ray `Ray::new(Vec3::new(-0.5, 1.25, 0.0), Vec3::new(0.0, 0.0, -1.0))`; assert `t` is about `2.0` within `1e-9`, `front_face` is true, `normal == Vec3::new(0.0, 0.0, 1.0)`, `u` is about `0.5` and `v` is about `0.25` (the relative point is `(-0.5, 1.25, 0)`, so this also proves the modulo).
  - `src/triangle.rs` `a_ray_through_the_triangle_records_its_barycentric_texture_coordinates`: `Triangle::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(1.0, 0.0, -2.0), Vec3::new(0.0, 1.0, -2.0))`, ray `Ray::new(Vec3::new(0.25, 0.25, 0.0), Vec3::new(0.0, 0.0, -1.0))`; assert `t` is about `2.0`, `front_face` is true, `normal == Vec3::new(0.0, 0.0, 1.0)`, `u` and `v` are each about `0.25`, all within `1e-9`.
  - `src/triangle.rs` `a_ray_beside_the_triangle_past_its_hypotenuse_misses`: same triangle, ray `Ray::new(Vec3::new(0.75, 0.75, 0.0), Vec3::new(0.0, 0.0, -1.0))`; assert the hit is `None`.
- Changed: none. Deleted: none.
- Fast gate: `cargo test` (the three new tests plus all existing ones), then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: the rendered image, because `scene()` gains a triangle and the image must change in its pixels only. Render after the change (command under Acceptance test) and confirm the triangle's flat normal colour appears. Agent-generation gate: none.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- Run `cargo run --release > /tmp/opencode/render-b2.ppm`, then `grep -m 1 '^127 127 255$' /tmp/opencode/render-b2.ppm`. Expected: one matching pixel line prints. That colour is the normal colouring of the triangle's outward normal `(0, 0, 1)`, so its presence proves the triangle is in the scene and rendered. The existing `cargo test` run proves the spheres and sky still render as before.
- Not required beyond this: no user judgement is involved, the check is mechanical.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Plane::hit` returns `None` for a ray parallel to the plane or a hit outside `t_min..t_max`, and otherwise records (u, v) along its two derived in-plane axes modulo 1 through `HitRecord::new`.
- [ ] `Triangle::hit` rejects rays parallel to its plane, hits outside the barycentric range and hits outside `t_min..t_max`; hits from behind record a back face, not a miss.
- [ ] `scene()` holds the triangle named in step 3 and no plane; the rendered image contains the `127 127 255` pixel line.
- [ ] Both B1 carry-over comments are reworded and `cross` carries no `#[allow(dead_code)]`.
- [ ] Named tests pass; test budget respected (REPO-RULES §3a): receipt reports 3 functions added, 0 changed, 0 deleted.
- [ ] Fast phase gate and the rendered-image conditional gate pass; no slow gate applies.
- [ ] No `docs/` page needed a change; `docs/requirements.md` items 8 and 9 are accurate and the repository map lists both new modules.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists.
- [ ] On passing evidence: compress this file into `phases/done/B2-planes-and-triangles.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.

**Exit:** the scene can hold planes and triangles, a rendered image shows the triangle, and all gates are green.
