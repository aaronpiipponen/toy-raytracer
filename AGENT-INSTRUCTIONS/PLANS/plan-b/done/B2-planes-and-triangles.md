## Phase B2 - Planes and triangles

**Status:** done.
**Depends on:** B1 (done).
**Gate level:** standard.

**Frozen contract:**
- `src/plane.rs` holds `Plane { point, normal }`. `Plane::new` stores `normal` normalized. `Plane::hit`
  solves the plane equation and returns `None` for a ray parallel to the plane or a hit outside
  `t_min..t_max`.
- A plane's `(u, v)` are the hit offset from `point` measured along two unit in-plane axes and wrapped
  with `rem_euclid(1.0)`, so both lie in `0..1`. The axes are `normal.cross(helper)` and
  `normal.cross(u_axis)`, with a helper axis chosen so the cross product is nonzero when the normal
  points along `x`.
- `src/triangle.rs` holds `Triangle { a, b, c }`. `Triangle::hit` uses Möller-Trumbore and returns
  `None` when the determinant is zero (a parallel ray or a zero-area triangle) or when the
  barycentric weights fall outside the triangle.
- A triangle's `(u, v)` are the barycentric weights of `b` and `c`. Its outward normal is
  `(b - a).cross(c - a)` normalized.
- Both shapes build records only through `HitRecord::new`, so `front_face` and the ray-facing normal
  follow B1's contract.
- `HittableList` accepts both shapes through `Box<dyn Hittable>` with no change.
- `src/main.rs` registers `plane` and `triangle`, imports `Triangle`, and adds a triangle to `scene()`
  at `(0.8, 0.0, -1.0)`, `(2.0, 0.0, -1.0)` and `(0.8, 1.4, -1.0)`. `Plane` stays outside the fixed
  scene and carries `#[allow(dead_code)]`.
- The two spheres render unchanged. The image adds the triangle in the upper right.
- `Vec3::cross` carries no `#[allow(dead_code)]` and no plan comment. The `mod rng` comment names no
  plan.

**Decisions later phases rely on:**
- A shape supplies its outward normal and its own `(u, v)` to `HitRecord::new`. A plane's axes come
  from its stored normal. A triangle's coordinates are barycentric.
- A parallel plane and a zero-determinant triangle return `None` rather than a record.

**Verification that proved it:** `cargo build`, `cargo test` (10 passed), `cargo clippy -- -D warnings`,
`cargo fmt --check` and `git diff --check` passed on `be9d4f8..8229a30`. The rendered PPM shows the
triangle in the upper right with both spheres unchanged. Tests added: a plane hit with modulo texture
coordinates, a triangle hit with barycentric coordinates, and a render test for the triangle pixel.
Three test functions added, none changed or deleted.

**Carry-over into B3:** none.
