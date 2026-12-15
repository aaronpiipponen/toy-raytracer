## Phase B3 - Bounding boxes (done)

**Status:** done.
**Depends on:** B2 (done; `phases/done/B2-planes-and-triangles.md`).

**Frozen contract:**

- `Aabb` in `src/aabb.rs` holds `minimum` and `maximum`. Its slab test accepts a single-point
  interval (strict `t_max < t_min` rejection), so a flat triangle's zero-thickness box passes to
  the object test. A zero direction component passes only when the ray origin lies inside that
  slab. No epsilon padding.
- The `Hittable` trait requires `bounding_box` returning `Option<Aabb>`: `Sphere` spans centre
  plus/minus radius, `Triangle` spans its vertices componentwise, and the infinite `Plane`
  returns `None`.
- `HittableList::hit` tests a `Some` box with `(t_min, limit)` before its object and always tests
  a `None`-boxed object. `HittableList::bounding_box` folds child boxes and is `None` for an empty
  list or a list holding a plane.
- No BVH, box cache, or second box-union helper exists; boxes are computed on demand.
