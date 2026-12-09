## Phase B3 - Bounding boxes

**Status:** done.
**Gate level:** standard.

**Frozen contract (later phases rely on this; current source owns the exact signatures):**
- `src/aabb.rs` holds `Aabb { min: Vec3, max: Vec3 }` with `Aabb::new(min, max)` and
  `Aabb::hit(ray, t_min, t_max) -> bool`. The corners are a documented precondition: `min <= max` on
  every axis, and nothing checks, swaps or normalises them. The slab test uses no epsilon, orders each
  slab's two crossings with `f64::min`/`f64::max`, and treats a zero direction component outside its
  slab as a miss and inside as no constraint.
- `Hittable` in `src/hittable.rs` carries `bounding_box(&self) -> Option<Aabb>` with a `None` default
  that means "always test this object", never "cannot be hit". Only `Sphere` (centre plus and minus
  the radius) and `Triangle` (componentwise vertex bounds) override it. `Plane` and `HittableList`
  keep the default, so an unbounded shape is always tested.
- `HittableList::hit` asks each object for its box on every pass and skips the object when the box
  misses, using the current nearest hit's `t` as the box test's `t_max`. It caches no box, keeps no
  hierarchy, sorts nothing and has no box-vs-box test, and its nearest-hit result is unchanged.
- `src/main.rs` registers `mod aabb;` as the first module. The scene, `ray_colour`, `render`, the
  camera and the output are unchanged by this phase.
- The rendered 200 by 100 image is byte-identical to the B2 image and PPM line 8348 still reads
  `127 91 250`, which proves the box test culls no visible hit.

**Invariants:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded rendering, reproducible output.
- `HitRecord`, `HitRecord::new`, each shape's `hit`, `docs/`, `README.md` and `Cargo.toml` are
  unchanged by this phase.

**Test and verification record:**
- 3 test functions added and none changed or deleted; the test budget holds.
- Fast gate and the rendered-image conditional gate passed on the committed tested head; the receipt
  names base `be22bbe` and head `63f6ead`.
