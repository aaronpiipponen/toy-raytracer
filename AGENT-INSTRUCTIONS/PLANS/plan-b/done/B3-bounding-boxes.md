## Phase B3 - Bounding boxes

**Status:** done.
**Depends on:** B2 (done).
**Gate level:** standard.

**Frozen contract:**
- `src/aabb.rs` holds `Aabb { min, max }` with `Aabb::new` and `Aabb::intersects(ray, t_min, t_max)`.
  The slab test clamps a running near/far interval to `t_min..t_max`; a zero direction axis accepts
  the ray only when the origin lies inside that slab; a boundary touch (`near == far`) counts as a
  crossing, so a flat box such as a triangle's is not culled. The predicate is conservative at an
  exact boundary, never wrong about a real overlap.
- `Hittable` gains `bounding_box(&self) -> Option<Aabb>`, documented as the box containing the whole
  object or `None` when the object has no finite box. All four implementations live beside their
  `hit`.
- `Sphere::bounding_box` returns the box from `center - radius` to `center + radius`;
  `Triangle::bounding_box` returns the per-axis minimum and maximum of its three vertices;
  `Plane::bounding_box` returns `None`; `HittableList::bounding_box` returns `None` because a list
  may hold a plane, and no caller tests a list's box.
- `HittableList::hit` computes the current nearest limit, skips an object whose box is `Some` and
  does not intersect `ray` in `t_min..limit`, and otherwise tests the object exactly as before. A
  `None` box is always tested.
- `src/main.rs` registers `mod aabb;` first; the scene, camera, render loop, output and normal
  colouring are unchanged.
- No `docs/` page changes: `docs/requirements.md` item 10 already states the box behavior, the plane
  exception and the list's box test. `AGENT-INSTRUCTIONS/LOCAL/project.md:5` names `aabb.rs`.

**Decisions later phases rely on:**
- A shape's box contains the whole shape, so missing the box means missing the shape; culling can
  never hide a nearer hit.
- Touching an object's box is not a miss, because a flat box (a triangle) and a tangent ray only
  touch the slab interval. An epsilon, a widened box and a clamped `t` are deliberately absent; a
  shape's own open `t_min..t_max` rule still decides whether a boundary hit is a hit.
- Culling uses the nearest hit found so far as its limit, so later objects are tested only when
  they could still be nearer.

**Verification that proved it:** `cargo build`, `cargo test` (13 passed), `cargo clippy -- -D
warnings`, `cargo fmt --check` and `git diff --check` passed on `8229a30..c666275`. The rendered PPM
is byte-identical to the clean B2 baseline. Tests added: a box hit/miss/parallel-inside test, a
triangle box-spans-vertices test, and a list-skips-a-missed-box test. Three test functions added,
none changed or deleted.

**Carry-over into Z1:** none. Z1 is the read-only closing survey and fixes nothing.
