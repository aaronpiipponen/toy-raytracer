## Phase B2 - Planes and triangles

**Status:** done.
**Depends on:** B1 (`HitRecord` carries `front_face`, `u`, `v`; `HitRecord::new` is the only constructor).
**Gate level:** standard.

**Frozen contract:**
- `src/plane.rs` holds `Plane { point: Vec3, normal: Vec3 }`; `Plane::new(point, normal)` stores the normal as a unit vector. Its hit returns `None` for a ray parallel to the plane (`|n · d| < 1e-8`) or with `t` outside the strict `t_min..t_max` bounds; otherwise it fills `(u, v)` from the hit point along two in-plane axes, modulo 1.
- The plane's in-plane axes come from the plane normal crossed with a helper axis: helper `(0, 1, 0)` when `|normal.x| > 0.9`, otherwise `(1, 0, 0)`. `u` uses the first axis and `v` the second.
- `src/triangle.rs` holds `Triangle { v0: Vec3, v1: Vec3, v2: Vec3 }`; `Triangle::new(v0, v1, v2)`. Its hit uses Möller-Trumbore and returns `None` for a parallel ray (`|edge1 · (d × edge2)| < 1e-8`), barycentric weights outside the triangle, or `t` outside the strict bounds. `(u, v)` are the barycentric weights of `v1` and `v2`.
- Neither shape culls back faces. Both pass an outward normal to `HitRecord::new`, which records the face side and returns the ray-facing normal.
- `src/main.rs` declares `plane` under `#[allow(dead_code)]` because no scene entry builds a `Plane`, declares `triangle`, imports `Triangle`, and adds one triangle to `scene()` with vertices `(1.0, 0.0, -2.0)`, `(2.0, 0.0, -2.0)` and `(1.5, 0.8, -2.0)`.
- `Vec3::cross` carries no `#[allow(dead_code)]` and no plan-referencing comment.

**Guarantees later phases rely on:**
- Every shape builds its record through `HitRecord::new`; no second constructor exists.
- `Plane` and `Triangle` each implement `Hittable`; `Plane` is compiled and tested but is not placed in the scene.
- The rendered image shows the triangle: row 43 from the top, column 137 is `127 127 255`, and the top row is sky.

**Verification:** fast gate and rendered-image acceptance passed: line 8741 is `127 127 255` and line 4 is `165 201 255`. Tests: three added (two for the plane, one for the triangle), none changed or deleted. No `docs/` page changed.
