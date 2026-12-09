## Phase B1 - Face side and texture coordinates (done)

**Status:** done.
**Gate level:** standard.

**Frozen contract:**
- `HitRecord` in `src/hittable.rs` carries `t`, `point`, `normal`, `front_face`, `u` and `v`.
- `normal` always points against the ray. `front_face` is true when the ray hit the outward side of the surface.
- `HitRecord::new(ray, t, point, outward_normal, u, v)` is the only constructor. It derives `front_face` from `ray.direction.dot(outward_normal)` and turns `normal` against the ray, so every shape records the face side the same way.
- `Sphere::hit` builds its record through `HitRecord::new` and fills `(u, v)` from the outward normal's longitude and latitude. A surface point gets the same `(u, v)` whether the ray hits it from outside or from inside.
- `HittableList` and `ray_colour` are unchanged. Normal colouring output is unchanged by recording the face side and texture coordinates.
- `docs/requirements.md` items 7 and 8 describe this behavior.

**Guarantees later phases rely on:**
- Build every hit record through `HitRecord::new`; never a struct literal and never a second face-side helper.
- A shape passes the outward normal and the shape's `(u, v)`, and `front_face` reports the side the ray hit.
