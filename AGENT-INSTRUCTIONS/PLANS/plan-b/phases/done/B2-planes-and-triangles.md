## Phase B2 - Planes and triangles (done)

**Status:** done. Frozen contract from commit `a8cc4c6`.

- `Plane` in `src/plane.rs` holds a `point` and a `normal`. `Plane::hit` works with the unit normal, returns `None` for a ray parallel to the plane or a hit outside `t_min..t_max`, and records (u, v) along two axes derived in `hit` from the unit normal, modulo 1, through `HitRecord::new`.
- `Triangle` in `src/triangle.rs` holds `v0`, `v1` and `v2`. `Triangle::hit` uses Möller-Trumbore with the `1e-12` determinant test, no back-face culling, and records barycentric (u, v) with weights on `v1` and `v2` through `HitRecord::new`. A hit from behind records a back face, not a miss.
- `scene()` in `src/main.rs` holds the two spheres and one triangle with vertices `(0.3, -0.5, -2.0)`, `(1.3, -0.5, -2.0)` and `(0.8, 0.5, -2.0)`. No plane is in the scene. `mod plane;` carries `#[allow(dead_code)]`.
- `Vec3::cross` in `src/vec3.rs` has production callers in both new shapes and carries no `dead_code` allowance.
- The scene list, the trait, the camera and the output format are unchanged by this phase. No dependency, no `unsafe`, no configuration.
