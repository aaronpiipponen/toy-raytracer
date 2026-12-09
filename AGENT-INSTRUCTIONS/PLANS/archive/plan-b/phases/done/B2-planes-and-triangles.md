## Phase B2 - Planes and triangles

**Status:** done.
**Gate level:** standard.

**Frozen contract (later phases rely on this; current source owns the exact signatures):**
- `src/plane.rs` holds `Plane { point: Vec3, normal: Vec3 }` with `Plane::new(point, normal)` and one
  `Hittable` implementation. Both fields are the shape's documented precondition: the normal must be
  unit length, and nothing checks or normalises it. A ray with `ray.direction.dot(normal) == 0.0` is
  parallel to the plane and misses; there is no epsilon guard. (u, v) come from the hit point's offset
  from the plane point along a tangent and bitangent built from the normal's smallest absolute axis and
  a cross product, each `rem_euclid(1.0)`.
- `src/triangle.rs` holds `Triangle { a: Vec3, b: Vec3, c: Vec3 }` with `Triangle::new(a, b, c)` and one
  Möller-Trumbore `Hittable` implementation. The vertices are a documented precondition: they are
  non-collinear and were never checked. (u, v) are the Möller-Trumbore barycentric weights of `b` and
  `c` (`u` in 0..=1, `v >= 0`, `u + v <= 1`), passed through unclamped. The outward normal is
  `edge1.cross(edge2).unit()` from the vertex winding, so `HitRecord::new` turns it against the ray and
  the triangle is hit from both sides.
- Both shapes build their record only through `HitRecord::new(ray, t, point, outward_normal, u, v)`, so
  their normals face against the ray and `front_face` is recorded the same way as for `Sphere`.
- `src/main.rs` registers both modules and `scene()` holds the two spheres plus one `Triangle` at
  `(1.2, 0.0, -2.0)`, `(2.2, 0.0, -2.0)`, `(1.7, 1.0, -1.7)`. The plane is not in the scene, so
  `mod plane;` carries the same module-level `#[allow(dead_code)]` as `mod rng;`.
- `Vec3::cross` is now used and carries neither an `#[allow(dead_code)]` nor a comment naming a plan.
- The rendered 200 by 100 image shows the triangle with the flat normal colour bytes `127 91 250`
  (PPM line 8348) while the spheres, ground and sky are unchanged.

**Invariants:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded rendering, reproducible output.
- `HitRecord`, `HitRecord::new`, `Hittable`, `HittableList`, `Sphere`, `ray_colour`, `render`, the
  camera, the output, `docs/` and `README.md` are unchanged by this phase.

**Test and verification record:**
- 3 test functions added and none changed or deleted; the test budget holds.
- Fast gate, the rendered-image conditional gate and the acceptance check passed on the committed
  tested head; the receipt names base `5b2ac04` and head `be22bbe`.
