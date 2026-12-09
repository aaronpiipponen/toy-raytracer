## Phase B1 - Face side and texture coordinates

**Status:** done.
**Depends on:** none; the starting raytracer (`e1293ef`, `e180476`).
**Gate level:** standard.

**Frozen contract:**
- `HitRecord` in `src/hittable.rs` carries `t`, `point`, `normal`, `front_face`, `u`, `v`. `normal` always points against the ray. `point` is the hit position and is read only by later product code.
- `HitRecord::new(ray, t, point, outward_normal, u, v)` is the only constructor. It sets `front_face` from `ray.direction.dot(outward_normal) < 0.0` and negates the normal on a back-face hit.
- A shape fills (u, v) itself and passes them in. Sphere takes them from the outward normal's latitude and longitude: `v = acos(-n.y) / PI` and `u = (atan2(-n.z, n.x) + PI) / (2 * PI)`. A back-face hit gets the same (u, v) as the same point seen from outside.
- Normal colouring in `src/main.rs` reads the ray-facing `normal` and is unchanged. The two scene spheres are hit from outside, so every current hit is a front-face hit and the rendered PPM is byte-identical to the base commit.

**Guarantees later phases rely on:**
- Every new shape builds its record through `HitRecord::new`; it never writes the struct directly.
- `front_face`, `u` and `v` are correct and unit-independent of the ray direction length. A shape may hand `HitRecord::new` any non-zero outward normal.
- Sphere texture coordinates are longitude `u` and latitude `v`, both in 0..=1 for a unit outward normal. Nothing clamps or wraps them.

**Verification:** fast gate and the rendered-image gate passed with the base PPM byte-identical. Tests: one sphere test gained a front-face assertion; two tests were added, one for a back-face hit and one for the near surface's (u, v). No test was deleted. No `docs/` page changed.
