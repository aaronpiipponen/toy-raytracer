## Phase B3 - Bounding boxes (done)

**Status:** done.
**Gate level:** standard.

**Frozen contract:**
- `src/aabb.rs` holds `Aabb` with two corners, `Aabb::new`, and its ray test. The test narrows the
  hit segment over the three slabs; a ray exactly parallel to a slab is kept only when its origin lies
  inside that slab, and the test is false when the segment misses the box. There is no epsilon.
- `Hittable` gained `bounding_box`, returning `Option<Aabb>`. `Sphere` returns the box around its
  centre and radius, `Triangle` the min/max of its three vertices, and `Plane` and `HittableList`
  return `None`: an infinite plane and the scene list have no finite box.
- `HittableList::hit` reads the nearest-hit limit first, then skips an object whose box the ray misses
  within `t_min..limit` before calling the object's `hit`. An object without a box is always tested.
  There is no cached box, hierarchy, second loop or second nearest-record path.
- `src/main.rs` declares `mod aabb`, and the repository map in `AGENT-INSTRUCTIONS/LOCAL/project.md`
  names `aabb.rs`.
- `docs/requirements.md` item 10 describes this behavior and is unchanged.
- The 200 by 100 render is byte-identical to the previous image: the triangle pixel `(40, 50)` is
  `(127, 127, 255)`, the sphere pixel `(100, 50)` is `(129, 126, 255)`, and the sky pixel `(0, 0)` has
  blue greater than red.
- Three test functions were added, for thirteen in total. No existing test changed or was deleted.
- No dependency, no `unsafe`, reproducible and single-threaded.

**Guarantees later phases rely on:**
- Every box is derived from the shape's own current fields, so it contains the object; no box is
  cached or stored.
- The scene list consults a box only inside the part of the ray it still needs, and an object with no
  box is never skipped.
- Changing a shape's geometry requires its `bounding_box` to follow, or the list can cull a visible
  object.
- The final scene must keep these known pixels unless a later phase deliberately changes the image.
