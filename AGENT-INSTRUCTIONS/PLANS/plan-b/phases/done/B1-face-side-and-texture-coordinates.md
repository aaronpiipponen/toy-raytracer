## Phase B1 - Face side and texture coordinates

**Status:** done.
**Depends on:** none; verified at head `3b89eda` from base `e180476`.
**Gate level:** standard.

**Frozen contract:**
- `HitRecord` in `src/hittable.rs` holds `t`, `point`, `normal`, `front_face`, `u`, `v`.
- `normal` always points against the ray. `front_face` is true when the ray hits the outward face.
- `HitRecord::new(ray, t, point, outward_normal, u, v)` is the only constructor. It sets
  `front_face = ray.direction.dot(outward_normal) < 0.0` and flips `outward_normal` when the dot is
  not negative.
- A shape passes a unit `outward_normal` and builds its record through `HitRecord::new`, so every
  shape records the face side the same way.
- A sphere fills `u` and `v` from the outward normal's latitude and longitude:
  `theta = acos(-normal.y)`, `phi = atan2(-normal.z, normal.x) + PI`, `u = phi / (2 * PI)`,
  `v = theta / PI`. The coordinates come from the outward normal, so a front-face and a back-face
  hit of one point give the same `(u, v)`.
- `ray_colour` in `src/main.rs` reads the ray-facing normal, and the fixed scene's rendered output
  is otherwise unchanged.
- `front_face`, `u` and `v` carry `#[allow(dead_code)]` because no product reader reads them.

**Guarantees later shapes rely on:**
- `HitRecord::new` owns the flip and the face-side derivation. A shape never computes `front_face`
  or the ray-facing normal itself.
- Texture coordinates are passed as the last two arguments and are not clamped or wrapped by the
  record.
