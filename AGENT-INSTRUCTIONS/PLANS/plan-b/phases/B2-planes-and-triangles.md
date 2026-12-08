## Phase B2 - Planes and triangles

**Status:** active.
**Depends on:** B1 (`phases/done/B1-face-side-and-texture-coordinates.md`): `HitRecord` carries
`front_face`, `u`, `v` and is built only through `HitRecord::new`.
**Scope:** two shapes that implement `Hittable`: an infinite plane in `src/plane.rs` (a point and a
normal) and a triangle in `src/triangle.rs` (three vertices, Möller-Trumbore). Each fills `(u, v)`
and passes a unit outward normal, and `HitRecord::new` records the face side and the ray-facing
normal. `scene()` in `src/main.rs` adds one triangle. No bounding box, material, camera, render-loop
or output change.
**Gate level:** standard - two bounded shape modules against the existing `Hittable` seam, a
fixed-scene image change, and no data, credential or cross-package seam.
**Simplicity statement:** the phase handles only a plane with a non-zero normal and a triangle with
three distinct vertices. A ray parallel to a plane or to a triangle's plane misses. Nothing clamps
or wraps `(u, v)` beyond the modulo 1 the requirement states, no coordinate is cached, and no legacy
or defensive code is added or deleted.

**Current state (verified):**
- `src/hittable.rs:9-21` - `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub front_face: bool, pub u: f64, pub v: f64 }`; `point`, `front_face`, `u`, `v` carry `#[allow(dead_code)]`.
- `src/hittable.rs:23-41` - `impl HitRecord { pub fn new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64) -> Self }`, the only constructor; it derives `front_face` and flips the normal.
- `src/hittable.rs:43-46` - `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }`, unchanged by this phase.
- `src/hittable.rs:49-71` - `HittableList` holds `objects: Vec<Box<dyn Hittable>>` and returns the nearest hit; unchanged by this phase.
- `src/sphere.rs:20-46` - `impl Hittable for Sphere::hit` is the pattern a shape follows: it selects `t`, computes `point = ray.at(t)`, builds a unit `outward_normal`, and returns `Some(HitRecord::new(ray, t, point, outward_normal, u, v))`.
- `src/main.rs:3-10` - the module list (`mod camera; mod hittable; mod ray; #[allow(dead_code)] mod rng; mod sphere; mod vec3;`) and the comment above `rng`.
- `src/main.rs:15-18` - imports; `src/main.rs:32-37` - `fn scene() -> HittableList` adds two spheres; `src/main.rs:24-30` - `ray_colour` reads `hit.normal`; `src/main.rs:40-52` - `render` iterates `row` from `height - 1` down to 0 and computes `v = row / (height - 1)`, so it pushes the top row first and the bottom row last; `src/main.rs:86-97` - the two render tests.
- `src/vec3.rs:21-29` - `pub fn cross(self, other: Vec3) -> Vec3`, carrying `// For the triangle normals the geometry plan adds.` and `#[allow(dead_code)]`; the new shapes make it used.
- `src/vec3.rs:17-19,31-37,75-80` - `dot`, `length`, `unit` and `Div<f64>`, used by the steps below; `src/ray.rs:11-18` - `Ray::new` and `Ray::at`.
- `src/main.rs:20-21` - `const WIDTH: usize = 200; const HEIGHT: usize = 100;`; `src/camera.rs:13-36` - the camera viewport is `x` in -2..2 and `y` in -1..1 at `z = -1`.
- `docs/requirements.md:23-30` - items 8 and 9 already state the plane and triangle behavior this phase makes real.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map line for `src/`, which does not yet name the two modules.

**Read first (do not invent):**
- `src/hittable.rs` - whole file; `HitRecord::new` and its `#[allow(dead_code)]` fields are the contract both shapes use.
- `src/sphere.rs` - whole file; the shape pattern and the test module shape.
- `src/main.rs` - whole file; the module list, imports, `scene`, `render` row order and tests.
- `src/vec3.rs` - whole file; `cross`, `dot`, `unit`, `Sub`, `Mul<f64>`, `Div<f64>` and `rem_euclid` availability on `f64`.
- `src/ray.rs` - whole file; `Ray::at` and the direction, which is not normalized.
- `src/camera.rs` - the viewport mapping used to compute the rendered triangle pixel.
- `docs/requirements.md` items 8 and 9 - the behavior this phase delivers.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate commands.

**Build plan:**
1. `src/plane.rs` - create the module with exactly this content:

   ```rust
   //! Infinite planes.

   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// An infinite plane through `point`, with a unit outward `normal`.
   pub struct Plane {
       pub point: Vec3,
       pub normal: Vec3,
   }

   impl Plane {
       /// A plane through `point`; `normal` is scaled to unit length.
       pub fn new(point: Vec3, normal: Vec3) -> Self {
           Plane {
               point,
               normal: normal.unit(),
           }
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
           let offset = point - self.point;
           let (u_axis, v_axis) = in_plane_axes(self.normal);
           let u = offset.dot(u_axis).rem_euclid(1.0);
           let v = offset.dot(v_axis).rem_euclid(1.0);
           Some(HitRecord::new(ray, t, point, self.normal, u, v))
       }
   }

   /// Two unit vectors perpendicular to `normal` and to each other.
   fn in_plane_axes(normal: Vec3) -> (Vec3, Vec3) {
       let helper = if normal.x.abs() > 0.9 {
           Vec3::new(0.0, 1.0, 0.0)
       } else {
           Vec3::new(1.0, 0.0, 0.0)
       };
       let u_axis = normal.cross(helper).unit();
       let v_axis = normal.cross(u_axis);
       (u_axis, v_axis)
   }
   ```

   `(u, v)` are the hit point's offset from `self.point` along two in-plane axes, each taken
   `rem_euclid(1.0)` so both lie in 0..1. The helper picks an axis that is never parallel to the
   normal: with a unit normal, `|normal.x| > 0.9` leaves the y helper far from parallel, and
   otherwise the x helper is at least 0.435 away from parallel.

2. `src/triangle.rs` - create the module with exactly this content:

   ```rust
   //! Triangles.

   use crate::hittable::{HitRecord, Hittable};
   use crate::ray::Ray;
   use crate::vec3::Vec3;

   /// A two-sided triangle with vertices `a`, `b` and `c`.
   pub struct Triangle {
       pub a: Vec3,
       pub b: Vec3,
       pub c: Vec3,
   }

   impl Triangle {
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
           let outward_normal = edge1.cross(edge2).unit();
           let point = ray.at(t);
           Some(HitRecord::new(ray, t, point, outward_normal, u, v))
       }
   }
   ```

   `u` and `v` are the Möller-Trumbore barycentric weights of vertices `b` and `c`, so the weight of
   `a` is `1 - u - v`. Both face sides hit, and `HitRecord::new` turns the outward normal against the
   ray.

3. `src/vec3.rs:21-29` - delete the comment `// For the triangle normals the geometry plan adds.` and
   the `#[allow(dead_code)]` attribute above `cross`; the new shapes call it, so it no longer needs
   either. Leave the function body unchanged.

4. `src/main.rs` - in this order:
   - Module list (`src/main.rs:3-10`): add `#[allow(dead_code)] mod plane;` between `mod hittable;`
     and `mod ray;`, and `mod triangle;` between `mod sphere;` and `mod vec3;`. The attribute keeps
     `cargo clippy -- -D warnings` clean because no scene entry uses `Plane`.
   - Imports (`src/main.rs:14-18`): add `use triangle::Triangle;` after `use sphere::Sphere;`.
   - `scene` (`src/main.rs:32-37`): keep both existing spheres and add, after them, exactly:

     ```rust
     world.add(Box::new(Triangle::new(
         Vec3::new(-1.6, -0.4, -1.0),
         Vec3::new(-0.8, -0.4, -1.0),
         Vec3::new(-1.2, 0.4, -1.0),
     )));
     ```

     The triangle lies in the viewport plane `z = -1`, left of the centre sphere's silhouette, and
     its winding gives an outward normal `(0.0, 0.0, 1.0)`.
   - Tests (`src/main.rs:82-97`): add the test named in `Tests` below after the existing tests.

5. `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - load the `my-workflow` skill first (edits under
   `AGENT-INSTRUCTIONS/` outside `PLANS/` are held otherwise), then add `plane.rs` (an infinite
   plane) and `triangle.rs` (a triangle) to the `src/` line, keeping the rest of the line and the
   file unchanged.

6. `docs/` - no page change. `docs/requirements.md` items 8 and 9 already describe plane and
   triangle hits, nothing it says becomes wrong, and `README.md` names no shape.

**Callers / wiring to update:**
- `src/main.rs:3-10` - the module list gains `plane` and `triangle`.
- `src/main.rs:14-18` - the imports gain `Triangle`; `Plane` is not imported because no product code
  constructs one.
- `src/main.rs:32-37` - `scene()` gains the one triangle.
- `src/main.rs:82-97` - the tests module gains the triangle pixel test.
- `src/vec3.rs:21-29` - `cross` loses its attribute and comment.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map gains the two module names.
- `src/hittable.rs`, `src/sphere.rs`, `src/ray.rs`, `src/camera.rs` - no change; `HitRecord::new` is
  the constructor both new shapes call.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; `HitRecord` is an in-memory value.

**Touched files:**
<!-- touched-files:start -->
- `src/plane.rs` - created: `Plane`, its `Hittable` implementation with in-plane `(u, v)`, the in-plane axes helper and a tests module.
- `src/triangle.rs` - created: `Triangle`, its Möller-Trumbore `Hittable` implementation with barycentric `(u, v)` and a tests module.
- `src/main.rs` - changed: `mod plane` (marked `#[allow(dead_code)]` because no scene entry uses a plane) and `mod triangle`, the triangle added to `scene()`, the triangle pixel test.
- `src/vec3.rs` - changed: `cross` loses its `#[allow(dead_code)]` and its plan comment because the new shapes use it.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - changed: repository map names `plane.rs` and `triangle.rs`.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add any dependency to `Cargo.toml`, do not use `unsafe`, and keep rendering single-threaded
  (domain invariants 1 and 3).
- Do not add a second way to build a `HitRecord` and do not compute `front_face` or the ray-facing
  normal inside a shape: pass a unit outward normal to `HitRecord::new`.
- Do not clamp, wrap or normalize `u` and `v` beyond `rem_euclid(1.0)` and the formulas above, and do
  not add recovery for a zero-length normal, a degenerate triangle or a duplicated vertex.
- Do not change `Hittable`, `HittableList`, `Sphere`, `ray_colour`, `render`, `to_byte`, `write_ppm`,
  `Camera` or the output format. The only scene change is the added triangle.
- Do not add a plane scene entry, a bounding box, a material, glass, or any shape module beyond
  `plane.rs` and `triangle.rs`.
- Do not touch `docs/`, `README.md` or `Cargo.toml`. The repository map line is the only
  documentation change.
- Do not add plan or phase references in code comments.

**Tests:**
- New (3 functions, the REPO-RULES §3a maximum for the phase, each proving a distinct behavior):
  - `src/plane.rs` - `a_ray_meets_the_plane_and_reports_in_plane_texture_coordinates`: plane
    `Plane::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 1.0))`, ray
    `Ray::new(Vec3::new(0.25, -0.5, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `Some`, `t` is
    about `2.0`, `front_face` is true, `normal == Vec3::new(0.0, 0.0, 1.0)`, `u` is about `0.5` and
    `v` is about `0.75`, each within `1e-9`.
  - `src/triangle.rs` - `a_ray_through_the_triangle_hits_it_with_barycentric_texture_coordinates`:
    triangle `Triangle::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(1.0, 0.0, -2.0), Vec3::new(0.0, 1.0, -2.0))`,
    ray `Ray::new(Vec3::new(0.25, 0.25, 0.0), Vec3::new(0.0, 0.0, -1.0))`; the hit is `Some`, `t` is
    about `2.0`, `front_face` is true, `normal == Vec3::new(0.0, 0.0, 1.0)`, `u` is about `0.25` and
    `v` is about `0.25`, each within `1e-9`.
  - `src/main.rs` - `the_scene_shows_a_triangle_left_of_the_sphere`: `render(WIDTH, HEIGHT)`, take
    `let column = 40; let row = 49;` and the pixel `pixels[(HEIGHT - 1 - row) * WIDTH + column]`.
    The loop pushes `row = HEIGHT - 1` first, so this index is column 40 and 0-based line 50 from the
    top (the 51st line). Assert its distance from `Vec3::new(0.5, 0.5, 1.0)` is below `1e-9`. The
    ray there hits the triangle at `t = 1` and misses both spheres, and the flat normal colour is
    `(normal + 1) * 0.5`.
- Changed: none. Deleted: none.
- Fast gate: `cargo test` (the three named tests plus the existing suite), then `cargo build`,
  `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: the rendered-image gate is required because `scene()` changes and the plan's
  move-on gate asks for a visible triangle. Agent-generation gate: none, no subagent or model file
  changes.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- 1. Render the fixed scene: `cargo run --release > /tmp/opencode/render-b2.ppm`. It exits 0, and the
  file starts with `P3` followed by `200 100`.
- 2. Check the triangle's pixels with the PPM as text: the pixel at column 40, the 51st line from the
  top is `127 127 255` (the flat normal colour), while the same line at column 20 is the sky
  gradient.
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

  Run it as `python3 /tmp/opencode/ppm2png.py /tmp/opencode/render-b2.ppm /tmp/opencode/render-b2.png`
  and open the PNG. It shows the sphere and ground of the earlier scene with a darker blue triangle
  left of the sphere. Delete the PPM, PNG and script when done.
- The three named tests and the two existing render tests prove the same pixels without the viewer,
  so the image check adds the whole-scene confirmation.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Plane` and `Triangle` implement `Hittable`, and every record they return comes from
  `HitRecord::new` with a unit outward normal.
- [ ] The plane fills `(u, v)` from the hit point's offset along two in-plane axes, each modulo 1.
- [ ] The triangle fills `(u, v)` from the Möller-Trumbore barycentric weights and is hit from both
  sides.
- [ ] `scene()` holds the triangle, and the rendered image shows it left of the sphere.
- [ ] `src/vec3.rs` `cross` is used and carries no `#[allow(dead_code)]` or plan comment.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 3 functions added, 0 changed, 0 deleted.
  Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate from `AGENT-INSTRUCTIONS/LOCAL/gates.md`
  pass; no slow gate applies.
- [ ] The repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names `plane.rs` and
  `triangle.rs`; `docs/requirements.md` items 8 and 9 are accurate and no page refers to a plan.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists; no separate user test was required.
- [ ] On passing evidence: compress this file into
  `done/B2-planes-and-triangles.md` (frozen contract only) and flip the `full-plan.md` status row to
  `done`.

**Exit:** the scene renders a darker blue triangle left of the sphere, and planes and triangles are
hittable through `Hittable` with `(u, v)`, a ray-facing normal and the recorded face side.
