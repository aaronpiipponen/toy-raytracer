## Phase B1 - Face side and texture coordinates (done)

**Status:** done.
**Depends on:** none.

**Frozen contract:**

- `HitRecord` in `src/hittable.rs` carries `t`, `point`, `normal`, `front_face`, `u` and `v`.
- `HitRecord::new(ray, t, point, outward_normal, u, v)` is the one constructor every shape uses.
  It sets `front_face` from the sign of the ray direction dotted with the outward normal and stores
  a `normal` that points against the ray.
- `Sphere::hit` in `src/sphere.rs` is the reference shape: it passes the outward normal and (u, v)
  from latitude and longitude to `HitRecord::new`, so a back-face hit of a point carries the same
  (u, v) as a front-face hit of that point.
- Later shapes follow the same rule: compute the outward normal and (u, v) at the hit point, then
  build the record through `HitRecord::new`. No struct literal outside that constructor.

**Carry-overs into B2:**

- Reword the plan-referencing comment at `src/main.rs:6` and the one at `src/vec3.rs:21` while
  touching those files, with no extra tests for them.
