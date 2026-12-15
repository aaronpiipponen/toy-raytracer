# Shared design: plan-a A2 + plan-b B2 (pair plan-a-A2+plan-b-B2)

Agreed by both orchestrators; plan-b led (its B1 landed first, `e180476..c817efe`).

## Target shape (at the release merge)

- `HitRecord` in `src/hittable.rs` carries `t`, `point`, `normal`, `front_face`, `u`, `v`, and
  `material: Rc<dyn Material>`. It derives `Clone`, not `Copy` (the `Rc` prevents `Copy`).
- `normal` always faces against the ray; `front_face` records whether the ray hit the front face
  (requirements item 7). No outward normal is stored separately.
- The sole constructor is
  `HitRecord::new(ray, t, point, outward_normal, u, v, material)`: it sets `front_face` from the
  sign of `ray.direction.dot(outward_normal)`, stores `outward_normal` negated on a back-face hit,
  and stores the material. No struct literal for `HitRecord` outside that constructor, tests
  included.
- `Sphere::hit` computes the outward normal and `(u, v)` from latitude and longitude, then calls
  `HitRecord::new`. Every later shape does the same: outward normal plus `(u, v)` at the hit point,
  then the constructor.
- `Lambertian` and `Metal` scatter unchanged through `hit.normal` (now ray-facing, which is also
  correct on back faces).

## What each plan does on its own branch

- plan-b (resolution phase B2r): no material exists on this branch. B2's `Plane` and `Triangle`
  already call B1's `HitRecord::new(ray, t, point, outward_normal, u, v)` as detailed in
  `plan-b/phases/B2-planes-and-triangles.md`; B2r confirms that and changes nothing about the
  record. Adding the material argument is release-merge work, not a resolution step.
- plan-a (resolution phase A2r): adapt A1's `HitRecord`, `Sphere::hit`, and the material tests to
  the B1 fields and the constructor with its material parameter, computing `(u, v)` from latitude
  and longitude. Then A2's `Dielectric` uses `hit.front_face` for the refraction ratio (`1/ior`
  entering, `ior` leaving) and `hit.normal` as the ray-facing frame normal for Snell's law,
  total internal reflection, and Schlick's approximation.

## Merge rule

No commits move between plan branches; neither branch is merged, rebased, or cherry-picked onto
the other. Each resolution phase is completable on its own branch before REL. The releases merge
both into the integration branch and resolve textual conflicts by this design: the merged
constructor gains the material parameter, `Sphere` (and `Plane`/`Triangle` once they gain
materials through later plan work) pass their material, and test literals become constructor calls.
