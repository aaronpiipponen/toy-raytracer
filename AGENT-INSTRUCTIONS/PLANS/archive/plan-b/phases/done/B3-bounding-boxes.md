## Phase B3 - Bounding boxes

**Status:** done.
**Depends on:** B2 (`Plane`, `Triangle`, `Sphere` and `HittableList` all implement `Hittable`; `Plane` is not in the scene).
**Gate level:** standard.

**Frozen contract:**
- `src/aabb.rs` holds `Aabb { min: Vec3, max: Vec3 }`, `Aabb::new(min, max)`, and `Aabb::hit(&Ray, t_min, t_max) -> bool`: a flat slab test over the three axes that multiplies by the reciprocal direction component, swaps near and far per axis, tightens `t_min`/`t_max`, and reports a miss as soon as the interval closes. A zero direction component needs no special case: the ordinary `f64` arithmetic and `f64::max`/`f64::min` NaN handling already accept or reject correctly.
- `Hittable` declares `hit` plus `bounding_box(&self) -> Option<Aabb>`.
- `HittableList::hit` tests each object's box against `t_min..limit` (where `limit` is the nearest hit's `t`, otherwise `t_max`) and skips the object when the box misses; an object whose `bounding_box` is `None` is always tested. `HittableList`'s own `bounding_box` is `None`.
- `Sphere` reports the box `center - (r, r, r)` to `center + (r, r, r)`; `Triangle` reports the component-wise min and max of its three vertices; `Plane` reports `None`.
- `src/main.rs` declares `mod aabb;` first. No scene, material, output or command-line change.

**Guarantees later phases rely on:**
- There is exactly one box test (`Aabb::hit`) and one culling site (`HittableList::hit`); shapes do not cache boxes and no hierarchy exists.
- `Plane` is compiled and tested with no bounding box and stays out of the scene.
- The rendered PPM is byte-identical to the pre-phase render, because culling only skips objects the ray misses.

**Verification:** fast gate and rendered-image gate passed; pre/post PPM `cmp` exit 0. Tests: three added (`Aabb::hit` accept/reject, sphere box, triangle box), one changed (the parallel-plane test also asserts `Plane::bounding_box()` is `None`), none deleted. No `docs/` page changed; `docs/requirements.md` item 10 stays accurate.
