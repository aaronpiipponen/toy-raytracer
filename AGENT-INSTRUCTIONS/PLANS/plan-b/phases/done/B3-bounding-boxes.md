## Phase B3 - Bounding boxes

**Status:** done.
**Depends on:** B2 (`phases/done/B2-planes-and-triangles.md`); verified at head `345084d` from base
`798c0cf`.
**Gate level:** standard.

**Frozen contract:**
- `src/aabb.rs` holds `Aabb { min: Vec3, max: Vec3 }`. `Aabb::new(a, b)` orders the two corners axis
  by axis, so either argument order gives the same box.
- `Aabb::hit(ray, t_min, t_max)` is the slab test over the three axes and returns whether the ray
  crosses the box with `t` in `t_min..=t_max`. A zero direction component keeps the slab interval
  when the origin lies inside that slab and misses otherwise, so no division by zero occurs; a
  zero-extent slab such as the triangle's plane still reports a crossing.
- `Hittable` has `fn bounding_box(&self) -> Option<Aabb>`, defaulting to `None`. `Sphere` reports
  its center plus and minus the radius on every axis. `Triangle` reports the per-axis minimum and
  maximum of its three vertices. `Plane` and `HittableList` keep the default and report no box.
- `HittableList::hit` tests each object's box against the current `t_min..limit` before calling
  `object.hit`, where `limit` is the nearest hit so far, and skips only an object whose box reports
  no crossing. An object with no box, the plane in particular, is always tested.
- `src/main.rs` declares `mod aabb;` first in the module list. No scene value constructs an `Aabb`.
- The rendered image is unchanged from B2: column 40 of the 51st pixel row from the top is
  `127 127 255`, column 20 of that row is `192 217 255`, and the image shows the sphere, the ground
  and the triangle left of the sphere. The receipt's `cmp` against a render of the base revision was
  byte-identical.
- Tests, three functions added and none changed or deleted:
  `a_ray_hits_the_box_only_where_it_passes_through` in `src/aabb.rs`,
  `the_sphere_reports_a_box_around_its_center` in `src/sphere.rs`, and
  `the_triangle_reports_a_box_around_its_vertices` in `src/triangle.rs`.
- The B2 carry-over doc comments are in place: `Plane::new` has the imperative one-sentence comment,
  and `Triangle::new` has its doc comment.
- The repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md` names `aabb.rs` as an axis-aligned
  bounding box.
- No dependency, no `unsafe`, rendering still single-threaded.

**Guarantees later phases rely on:**
- Box culling is an early rejection only: it never changes which hit is nearest, and the fixed
  scene's image is byte-identical to B2.
- `Aabb` is an in-memory value with no serialized form, configuration key or retained record.
- A new `Hittable` shape reports a box by overriding `bounding_box`; leaving the default means it is
  always tested.
