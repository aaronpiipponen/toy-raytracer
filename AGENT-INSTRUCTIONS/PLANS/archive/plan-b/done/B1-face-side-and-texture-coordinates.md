## Phase B1 - Face side and texture coordinates

**Status:** done.
**Gate level:** standard.
**Frozen at:** commit `ada7172` on branch `plan-b` (base `e180476`).

**Frozen contract:**
- `HitRecord` in `src/hittable.rs` holds `t`, `point`, `normal`, `front_face`, `u` and `v`. `normal`
  always points against the incoming ray; `front_face` is true when the ray met the outside of the
  surface.
- `HitRecord::new(ray, t, point, outward_normal, u, v)` is the only constructor. It computes
  `front_face = ray.direction.dot(outward_normal) < 0.0`, flips `outward_normal` when the hit is on the
  back face, and stores the ray-facing normal. Every shape builds its records through it and never
  through a struct literal.
- `Sphere::hit` derives (u, v) from the outward normal, not the ray-facing normal: `theta =
  acos(-n.y)`, `phi = atan2(-n.z, n.x) + PI`, `u = phi / (2*PI)`, `v = theta / PI`. The same surface
  point therefore gets the same coordinates from either side.
- `src/main.rs` normal colouring was not edited and the rendered PPM is byte-identical to `e180476`.
- Test budget: 2 test functions added (back-face hit, sphere texture coordinates), 1 existing test
  extended with `front_face`, 0 deleted.

**Carry-over for B2:** `src/main.rs:6` and `src/vec3.rs:21` still carry comments that mention plans,
from the starting tree. B2 removes both; `Vec3::cross` also loses its `#[allow(dead_code)]`, because
the triangle uses it in non-test code.
