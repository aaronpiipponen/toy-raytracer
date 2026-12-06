## Phase A2r - Adopt the face-side hit record

**Status:** done.
**Gate level:** standard.
**Frozen at:** commit `58c23a4` on branch `plan-a` (base `146f97a`).

**Frozen contract:**
- `HitRecord` in `src/hittable.rs` holds `t`, `point`, `normal`, `front_face`, `u`, `v` and
  `material: Rc<dyn Material>`, in that field order. It derives nothing, because it holds an `Rc`.
  `front_face`, `u` and `v` carry `#[allow(dead_code)]` until a material and a shape read them.
- `HitRecord::new(ray, t, point, outward_normal, u, v, material)` is the only constructor.
  `front_face` is `ray.direction.dot(outward_normal) < 0.0`. The stored `normal` is `outward_normal`
  on a front-face hit and its negation on a back-face hit, so it always faces against the ray. It
  does not renormalise, clamp or guard a degenerate ray.
- `Sphere::hit` computes the outward normal and the latitude/longitude coordinates
  `theta = acos(-normal.y)`, `phi = atan2(-normal.z, normal.x) + PI`, `u = phi / (2 * PI)`,
  `v = theta / PI`, and builds the record through `HitRecord::new` with a clone of its material.
  No struct literal remains in `src/sphere.rs`.
- The material tests build every record through `HitRecord::new`; `a_metal_reflection_blurred_into_the_surface_is_absorbed`
  supplies the only reachable absorption case now that the stored normal always faces the ray.
- The scene, `src/main.rs`, the `Material` trait, the materials, the bounce loop and the output are
  unchanged by this phase.
- The rendered scene's contents are unchanged. Grazing rays that enter the ground sphere with a near
  root below `t_min` take the far root, so the hit is on its back face and receives the ray-facing
  normal. The rendered bytes are therefore not identical to the A1 render.
- Test budget: 2 test functions added, 4 changed, 0 deleted.

**Carry-over for A2:** `Dielectric` reads `hit.front_face` to choose entering or leaving and uses the
ray-facing `hit.normal` for its cosine; it adds no second face flag.
