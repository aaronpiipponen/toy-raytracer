## Phase B1 - Face side and texture coordinates

**Status:** done.
**Gate level:** standard.

**Frozen contract (later phases rely on this; current source owns the exact signatures):**
- `HitRecord` in `src/hittable.rs` carries `t`, `point`, `normal`, `front_face`, `u` and `v`. `normal`
  always faces against the ray. `front_face` is true when the ray meets the outward normal from
  outside and false from inside. `point`, `front_face`, `u` and `v` carry `#[allow(dead_code)]`
  while only tests read them.
- A hit record is built only through `HitRecord::new(ray, t, point, outward_normal, u, v)`. It
  derives the face side from the sign of `ray.direction.dot(outward_normal)` and flips the normal
  for a back face, so every shape records the face side the same way.
- `Sphere::hit` fills (u, v) from the outward normal: `v = acos(-normal.y) / PI` and
  `u = (atan2(-normal.z, normal.x) + PI) / (2 * PI)`. A front-face and a back-face hit of the same
  surface point give the same (u, v).
- The normal-colouring in `src/main.rs` reads the ray-facing normal and the rendered PPM at the
  default 200 by 100 stays byte-identical to the pre-phase image.

**Invariants:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded rendering, reproducible output.
- `Hittable`, `HittableList`, `ray_colour`, `render`, the scene, camera and output are unchanged.

**Test and verification record:**
- 2 test functions added and 1 existing function gained one assertion; the test budget holds.
- Fast gate and the rendered-image conditional gate passed on the committed tested head; the
  receipt names base `e180476` and head `5b2ac04`.
