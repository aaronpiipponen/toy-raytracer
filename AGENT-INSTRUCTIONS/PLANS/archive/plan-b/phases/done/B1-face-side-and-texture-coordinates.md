## Phase B1 - Face side and texture coordinates (done)

**Status:** done. Frozen contract from commit `6d58367`.

- `HitRecord` in `src/hittable.rs` carries `t`, `point`, `normal`, `front_face`, `u` and `v`. Later shapes fill the same record.
- `HitRecord::new(ray, t, point, outward_normal, u, v)` in `src/hittable.rs` is the only constructor. It sets `front_face` from the sign of `ray.direction.dot(outward_normal)` and stores a normal that faces against the ray.
- `Sphere::hit` in `src/sphere.rs` passes the outward normal `(point - center) / radius` and texture coordinates from that outward normal: `theta = (-y).acos()`, `phi = (-z).atan2(x) + PI`, `u = phi / (2 * PI)`, `v = theta / PI`. Texture coordinates come from the outward normal, so a back-face hit of a point carries the same (u, v) as a front-face hit of that point.
- The scene render is unchanged. No dependency, no `unsafe`, no configuration.

## Carry-overs

- `src/main.rs:6` - the comment refers to work the plans add. Reword it to state present behaviour in phase B2.
- `src/vec3.rs:21` - the comment refers to work the geometry plan adds. Reword it in phase B2 and drop `cross`'s `dead_code` allowance once the triangle uses it.
