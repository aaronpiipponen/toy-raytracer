## Phase A2r - Align the hit record with the shared shape

**Status:** done.
**Frozen at:** `7c92a7a65f612937040add683dfb7e1db59b8c4b`.

## Contract later phases depend on

- `HitRecord` in `src/hittable.rs` carries `t`, `point`, `normal`, `front_face`, `u`, `v` and
  `material: Rc<dyn Material>`, and derives `Clone`, not `Copy`.
- `normal` always faces against the ray. `front_face` records the face side. No outward normal is
  stored beside `normal`.
- `HitRecord::new(ray, t, point, outward_normal, u, v, material)` is the sole constructor: it sets
  `front_face` from the sign of `ray.direction.dot(outward_normal)` and stores the outward normal
  negated on a back-face hit. No `HitRecord` struct literal exists outside that constructor.
- `Sphere::hit` computes the outward normal and `(u, v)` from latitude and longitude, then calls
  the constructor with a clone of the sphere material.
- `Lambertian` and `Metal` scatter through the ray-facing `normal` unchanged.

## Invariants preserved

- No dependency in `Cargo.toml`; standard library only.
- Rendering stays single-threaded with no `unsafe`.
