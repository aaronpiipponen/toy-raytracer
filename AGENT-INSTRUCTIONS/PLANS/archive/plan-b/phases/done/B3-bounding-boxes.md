## Phase B3 - Bounding boxes (done)

**Status:** done. Frozen contract from commit `e2a5a41`.

- `Aabb` in `src/aabb.rs` holds `min` and `max` corners. `Aabb::hit` is the slab test over `t_min..t_max`: a zero direction component with the origin outside that axis slab is a miss, and rejection needs a strictly empty surviving interval, so a flat box still passes to the object's own `hit`. `Aabb::surrounding` returns the smallest box containing two boxes.
- `Hittable` in `src/hittable.rs` requires `bounding_box(&self) -> Option<Aabb>` alongside `hit`. `Sphere` reports the box from its center minus and plus the radius on every axis, `Triangle` reports the exact componentwise min and max of its vertices with no padding, and `Plane` reports `None` because the plane is infinite.
- `HittableList::hit` tests each object's box against the current nearest-hit limit before the object and always tests a plane. `HittableList::bounding_box` reports `None` for an empty list or a list holding a plane, and the surrounding box of its objects otherwise.
- Boxes are computed on demand and stored on no shape. There is no BVH or cache. The rendered image is unchanged byte for byte. No dependency, no `unsafe`, no configuration.
