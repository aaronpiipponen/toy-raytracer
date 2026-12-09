## Phase B1 - Face side and texture coordinates (done)

**Frozen contract**

- `HitRecord` in `src/hittable.rs` carries `t`, `point`, `normal`, `front_face`, `u` and `v`.
- `normal` always faces against the ray. `front_face` is true when the ray direction dotted with
  the outward normal is negative.
- `HitRecord::new(ray, t, point, outward_normal, u, v)` is the only construction site of a record.
  Every shape builds its hit through it, so the face side is recorded the same way everywhere.
- `Sphere::hit` computes the outward normal from the hit point and the center, then fills `(u, v)`
  from its latitude and longitude: `theta = acos(-outward.y)`, `phi = atan2(-outward.z, outward.x)
  + PI`, `u = phi / (2*PI)`, `v = theta / PI`. Both come from the outward normal, so a front-face
  and a back-face hit of the same point give the same `(u, v)`.
- The `Hittable` trait, `HittableList`, `ray_colour`, `render`, the scene and the output are
  unchanged. The rendered PPM is byte-identical to the pre-phase image.

**Verified**

- Tests: `a_ray_through_the_center_hits_the_near_surface` (now also asserts `front_face`), a new
  `a_ray_from_inside_the_sphere_hits_the_back_face`, and a new
  `the_near_surface_has_texture_coordinates_from_latitude_and_longitude`.
- `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` and
  `git diff --check` pass; the rendered image is byte-identical.
