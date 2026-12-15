## Phase B2 - Planes and triangles (done)

**Status:** done.
**Depends on:** B1 (done; `phases/done/B1-face-side-and-texture-coordinates.md`) and
B2r (done; `phases/done/B2r-confirm-the-hit-record-shape.md`).

**Frozen contract:**

- `Plane` in `src/plane.rs` holds a `point`, a `normal` (stored as given, not normalised) and two
  unit in-plane axes, `u_axis` and `v_axis`, built in `Plane::new` from the smallest-|component|
  world axis. `Plane::hit` returns `None` for a ray parallel to the plane, and otherwise a record
  through `HitRecord::new` whose (u, v) are the hit position's projections on the stored axes,
  modulo 1.
- `Triangle` in `src/triangle.rs` holds three vertices `v0`, `v1`, `v2`. `Triangle::hit` is the
  Möller-Trumbore test: interior rays return a record through `HitRecord::new` with barycentric
  (u, v) toward `v1` and `v2`, the outward normal from the winding, and exterior or out-of-range
  rays return `None`.
- Neither shape takes, stores or passes a material on this branch; the constructor's material
  parameter arrives only at the release merge (shared design in
  `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`).
- `scene()` in `src/main.rs` adds one triangle in the upper-left sky, winding toward the camera.
  No plane is in the scene yet.
