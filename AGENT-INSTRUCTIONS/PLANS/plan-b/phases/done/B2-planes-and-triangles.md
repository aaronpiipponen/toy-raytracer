## Phase B2 - Planes and triangles

**Status:** done.
**Depends on:** B1 (`phases/done/B1-face-side-and-texture-coordinates.md`); verified at head `798c0cf`
from base `3b89eda`.
**Gate level:** standard.

**Frozen contract:**
- `src/plane.rs` holds `Plane { point: Vec3, normal: Vec3 }`. `Plane::new(point, normal)` stores the
  normal scaled to unit length.
- `Plane::hit` intersects the ray with the plane. A ray parallel to the plane misses, as does a `t`
  outside the interval. It fills `u` and `v` from the hit point's offset from `point`, projected onto
  two unit in-plane axes and taken `rem_euclid(1.0)`, so both lie in 0..1.
- `src/triangle.rs` holds `Triangle { a: Vec3, b: Vec3, c: Vec3 }`, created by `Triangle::new(a, b, c)`.
- `Triangle::hit` uses Möller-Trumbore. A ray parallel to the triangle's plane misses, as does a
  barycentric point outside the triangle or a `t` outside the interval. `u` and `v` are the
  barycentric weights of `b` and `c`, so the weight of `a` is `1 - u - v`. Both face sides are hit.
- Both shapes pass a unit outward normal to `HitRecord::new`, which owns the face-side derivation and
  the flip. Neither shape computes either itself, and no other `HitRecord` constructor exists.
- `Vec3::cross` is used by both shapes and carries neither `#[allow(dead_code)]` nor a comment.
- `src/main.rs` declares `mod plane` with `#[allow(dead_code)]` because no scene entry constructs a
  plane, and `mod triangle`. `scene()` adds one triangle with vertices `(-1.6, -0.4, -1.0)`,
  `(-0.8, -0.4, -1.0)` and `(-1.2, 0.4, -1.0)`.
- The scene renders the triangle as a darker blue shape left of the sphere. Column 40 of the 51st
  pixel row from the top is `127 127 255`; column 20 of that row is `192 217 255`.
- Tests, three functions added and none changed or deleted:
  `a_ray_meets_the_plane_and_reports_in_plane_texture_coordinates` in `src/plane.rs`,
  `a_ray_through_the_triangle_hits_it_with_barycentric_texture_coordinates` in `src/triangle.rs`, and
  `the_scene_shows_a_triangle_left_of_the_sphere` in `src/main.rs`.
- The repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names `plane.rs` and `triangle.rs`.

**Carry-over into B3 (documentation style, no new tests, no behavior change):**
- `Plane::new` has no imperative doc comment and its current sentence contains a semicolon. Give it
  the doc comment `Create a plane through `point` with `normal` scaled to unit length.`
- `Triangle::new` has no doc comment. Add the doc comment
  `Create a two-sided triangle from vertices `a`, `b` and `c`.`

**Guarantees later phases rely on:**
- A shape is reached only through `Hittable::hit`, and every record it returns comes from
  `HitRecord::new` with a unit outward normal.
- `Triangle` is two-sided: a back-face hit differs only in the recorded normal and `front_face`.
- The fixed scene's image is pinned by the sphere-centre, top-row and triangle-pixel tests.
