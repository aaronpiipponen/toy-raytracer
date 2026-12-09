## Phase B2 - Planes and triangles (done)

**Frozen contract**

- `Plane` in `src/plane.rs` is a point and a normal. `Plane::new` stores the normal normalized.
  A ray parallel to the plane misses. A hit's `(u, v)` are the hit point's position along two
  in-plane axes, each modulo 1.
- `Triangle` in `src/triangle.rs` is three vertices. `Triangle::hit` uses Möller-Trumbore and fills
  `(u, v)` with the barycentric coordinates. A ray parallel to the triangle's plane, a ray that
  misses it, and a degenerate (zero-area) triangle all miss.
- Both shapes build every hit through `HitRecord::new`, so the normal faces against the ray and the
  face side is recorded exactly as for `Sphere`.
- The fixed scene in `src/main.rs::scene()` holds the two spheres and one triangle above them. No
  plane is in the scene, so `mod plane` carries `#[allow(dead_code)]`.
- `Vec3::cross` in `src/vec3.rs` is live product code with no dead-code allowance and no comment
  naming a plan.
- `HitRecord`, `Sphere`, `HittableList`, `ray_colour`, `Camera`, `render`, `src/rng.rs`, the output
  and `Cargo.toml` are unchanged.

**Carried over to B3**

- The comment above `mod plane` in `src/main.rs` contains a semicolon, which
  `DOCUMENTATION-STYLE-GUIDE.md` forbids in governed prose. B3 rewrites it.

**Verified**

- Tests added: `src/plane.rs::a_ray_hits_the_plane_with_texture_coordinates`,
  `src/triangle.rs::a_ray_hits_the_triangle_with_barycentric_coordinates`, and
  `src/main.rs::tests::the_triangle_is_rendered_above_the_sphere`. No test was deleted.
- `cargo build`, `cargo test` (10 passed), `cargo clippy -- -D warnings`, `cargo fmt --check` and
  `git diff --check` pass at `3c7692e`.
- The rendered image is a 200 by 100 Netpbm `P3` image with 580 pixels of the triangle's
  `(127, 127, 255)` normal colour in the upper centre.
