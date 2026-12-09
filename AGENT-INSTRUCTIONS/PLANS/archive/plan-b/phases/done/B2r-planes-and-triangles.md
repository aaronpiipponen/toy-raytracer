## Phase B2r - Planes and triangles (done)

**Status:** done.
**Gate level:** standard.

**Frozen contract:**
- `src/plane.rs` holds `Plane { point: Vec3, normal: Vec3 }` and `Plane::new(point, normal)`. `hit` returns `None` when the ray direction is exactly perpendicular to the normal, and otherwise builds its record through `HitRecord::new(ray, t, point, normal, u, v)` with the unit outward normal.
- Plane texture coordinates come from two axes in the plane derived from the outward normal: `axis_u` is the unit cross of the normal with `(1, 0, 0)`, or with `(0, 1, 0)` when `|normal.x|` is at least 0.9, and `axis_v` is the unit cross of the normal with `axis_u`. `u` and `v` are the hit offset from `point` along those axes, each `rem_euclid(1.0)`.
- `src/triangle.rs` holds `Triangle { a: Vec3, b: Vec3, c: Vec3 }` and `Triangle::new(a, b, c)`. `hit` uses Möller-Trumbore, rejects `|determinant| < 1e-9`, rejects a hit outside the edges (`u` outside 0..=1, or `v < 0`, or `u + v > 1`), and builds its record through `HitRecord::new(ray, t, point, outward_normal, u, v)` with `outward_normal = (b - a) × (c - a)` normalized.
- Triangle `u` and `v` are the barycentric weights of `b` and `c`, so the weight of `a` is `1 - u - v`.
- Both shapes carry no material. They accept a hit from either side, and `HitRecord::new` sets `front_face` and the ray-facing normal.
- `Vec3::cross` is used by both shapes and carries no dead-code allowance.
- `src/main.rs` declares `mod plane` (with dead-code allowed because the scene holds none) and `mod triangle`, imports `Triangle`, and `scene()` holds two spheres and one triangle at `(-1.6, -0.4, -1)`, `(-0.8, -0.4, -1)` and `(-1.2, 0.4, -1)`. The triangle takes three vertices only.
- `docs/requirements.md` items 8 and 9 describe this behavior. The repository map names `plane.rs` and `triangle.rs`.

**Guarantees later phases rely on:**
- Build every record through `HitRecord::new`; never a struct literal and never a second face-side helper.
- The release merge adds the material field and argument to `Plane`, `Triangle` and the scene's triangle, and replaces the branch constructor with the shared seven-argument one.
- The fixed image shows one blue triangle left of the centre sphere, at `(40, 50) == (127, 127, 255)`, with the sky and the sphere otherwise unchanged.
