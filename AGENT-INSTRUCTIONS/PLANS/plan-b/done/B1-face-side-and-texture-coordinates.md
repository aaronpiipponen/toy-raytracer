## Phase B1 - Face side and texture coordinates [DONE]

Implemented and verified on branch `plan-b` at `cc1abf2` (base `e180476`). Build instructions
retired. Later phases consume these frozen contracts:

- `src/hittable.rs` `HitRecord` has the fields `t`, `point`, `normal`, `front_face`, `u`, `v`;
  `normal` always faces against the ray and `front_face` records whether the ray hit the outward
  side.
- `HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64) -> Self`
  is the only constructor. It sets `front_face` from `ray.direction.dot(outward_normal) < 0.0` and
  negates `outward_normal` for a back-face hit. Every shape builds its record through it and never
  writes a struct literal.
- `Sphere::hit` fills `u = phi / (2.0 * PI)` from longitude and `v = theta / PI` from latitude of
  the outward normal, so a front-face and a back-face hit of the same point carry the same
  `(u, v)`.
- The normal-colouring render in `src/main.rs` is untouched and the rendered PPM is byte-identical
  to the base commit.
- Known carry-over: `Vec3::cross` in `src/vec3.rs` has an `#[allow(dead_code)]` attribute and a
  comment that names the geometry plan. Phase B2 removes both because the triangle uses `cross`.
