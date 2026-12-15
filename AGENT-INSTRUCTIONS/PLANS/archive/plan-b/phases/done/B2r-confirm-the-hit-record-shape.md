## Phase B2r - Confirm the hit record shape (done)

**Status:** done.
**Depends on:** B1 (done; `phases/done/B1-face-side-and-texture-coordinates.md`).

**Frozen contract:**

- `HitRecord` in `src/hittable.rs` carries `t`, `point`, `normal`, `front_face`, `u` and `v`, and
  derives `Clone, Copy, Debug`. No material exists on this branch.
- `HitRecord::new(ray, t, point, outward_normal, u, v)` is the one constructor. It sets
  `front_face` from the sign of `ray.direction.dot(outward_normal)`, stores `normal` facing against
  the ray, and contains the only struct literal for `HitRecord`.
- `Sphere::hit` computes the outward normal and (u, v) from latitude and longitude, then calls
  `HitRecord::new`.
- The `material: Rc<dyn Material>` field and the material parameter of the constructor belong to
  the shared design `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` and arrive only at
  the release merge. A later merged `HitRecord` derives `Clone`, not `Copy`.
