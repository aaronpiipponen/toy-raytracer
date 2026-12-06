## Phase B2 - Planes and triangles

**Status:** done.
**Gate level:** standard.
**Frozen at:** commit `db9e98f` on branch `plan-b` (base `ada7172`).

**Frozen contract:**
- `src/plane.rs` holds `Plane { pub point: Vec3, pub normal: Vec3 }` and
  `Plane::new(point, normal)`, which stores a unit normal. `Plane::hit` returns `None` for a ray
  parallel to the plane (the one threshold, `|direction · normal| < 1e-9`) and otherwise returns a
  record from `HitRecord::new` with `t`, the point, the face side and texture coordinates. `u` is the
  hit point along the world y axis crossed with the normal (the world x axis when
  `|normal.y| >= 0.9`), `v` is along the normal crossed with that axis, and each is reduced with
  `rem_euclid(1.0)` into `0..1`.
- `src/triangle.rs` holds `Triangle { pub a: Vec3, pub b: Vec3, pub c: Vec3 }` and
  `Triangle::new(a, b, c)`. `Triangle::hit` is the two-sided (unculled) Möller-Trumbore intersection
  with the same `1e-9` parallel threshold. `u` and `v` are the barycentric coordinates of the hit, the
  outward normal follows the vertex winding `a -> b -> c`, and the record comes from
  `HitRecord::new`.
- Both new shapes build their record through the six-argument `HitRecord::new`; `HitRecord` and
  `Sphere` are unchanged, and neither shape holds a material on this branch.
- `src/main.rs` declares `#[allow(dead_code)] mod plane;` and `mod triangle;` and imports `Triangle`.
  `scene()` contains exactly the two spheres and one triangle with vertices `(-1.6, 0.2, -2.0)`,
  `(1.6, 0.2, -2.0)` and `(0.0, 1.6, -2.0)`; the plane stays out of the scene. `ray_colour`, `render`,
  `write_ppm` and `main` are unchanged.
- The plan-referencing `rng` comment in `src/main.rs` and the `cross` comment with its
  `#[allow(dead_code)]` in `src/vec3.rs` are gone.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` names `plane.rs` and `triangle.rs` in its repository map.
- `docs/requirements.md` items 8 and 9 describe this behavior and item 10 stays accurate; no page
  wording changed.
- Test budget: 3 test functions added (plane modulo hit, triangle barycentric hit, triangle outside
  miss), 0 changed, 0 deleted.
