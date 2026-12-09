# Shared design: plan-a A1 + plan-b B2 (hit record and scene)

Written by the plan-b orchestrator (leader) with the plan-a orchestrator's confirmation on
2026-12-08. Authoritative for both plan branches and for the release that merges them.

## Target on the integration branch

`HitRecord` in `src/hittable.rs`:

```rust
pub struct HitRecord {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,       // always against the ray
    pub front_face: bool,
    pub u: f64,
    pub v: f64,
    pub material: Rc<dyn Material>,
}
```

No `Copy` and no derive (the `Rc` forbids `Copy`, and no test needs `Debug`). `HittableList::hit`
reads the running limit with `nearest.as_ref().map_or(t_max, |hit| hit.t)`.

One constructor, the only one shapes use:

```rust
HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64,
               material: Rc<dyn Material>) -> Self
```

It sets `front_face = ray.direction.dot(outward_normal) < 0.0`, turns `normal` against the ray and
stores the material.

Every shape owns its material and takes it as the last `new` argument:
`Sphere::new(center, radius, material)`, `Plane::new(point, normal, material)`,
`Triangle::new(a, b, c, material)`. Each `hit` passes the outward normal, its own `(u, v)` and
`Rc::clone(&self.material)` to `HitRecord::new`.

Scene, in this order: centre diffuse `(0.7, 0.3, 0.3)`, ground diffuse `(0.8, 0.8, 0.8)`, metal at
`(0.85, -0.25, -1.3)` radius `0.25` with albedo `(0.8, 0.8, 0.8)` and fuzz `0.3`, then the triangle
at `(-1.6, -0.4, -1)`, `(-0.8, -0.4, -1)`, `(-1.2, 0.4, -1)` with diffuse `(0.2, 0.4, 0.8)`.
`ray_colour(ray, world, rng)` is A1's bounce loop with gamma 2 in `to_byte`.

## What each branch changes

**plan-a, resolution phase A1r** (carries A1's work): adds `material` to `HitRecord` and `Sphere`,
and builds records through the branch form `HitRecord::new(ray, t, point, outward_normal, material)`,
which turns the normal against the ray and stores no flag. Its branch has no `front_face`, `u` or `v`
(those are plan-b's B1) and no geometry shapes. A1's scene has only outside hits, so its image and
checks are unchanged.

**plan-b, resolution phase B2r** (carries B2's work): adds `Plane` and `Triangle` with no material,
calling plan-b's branch constructor `HitRecord::new(ray, t, point, outward_normal, u, v)`, and adds
the triangle to `scene()` without a material argument. It does not touch materials.

Each branch must compile and pass its own gates alone. Neither branch imports the other's new
module.

## Release merge steps

1. Take the union record above: `material` field plus `front_face`, `u`, `v`; one 7-argument
   `HitRecord::new`; the `as_ref` limit read.
2. Give `Plane` and `Triangle` a `material: Rc<dyn Material>` field and a `new` argument, and pass it
   to `HitRecord::new`; `Sphere` already has it from A1.
3. Compose `scene()` as plan-a's centre, ground and metal lines plus plan-b's triangle line, and add
   the triangle's material argument `Rc::new(Lambertian::new(Colour::new(0.2, 0.4, 0.8)))`. Neither
   branch can add it: plan-a has no triangle, plan-b has no material.
4. Keep A1's bounce loop and gamma, and B2's shape math and tests, unchanged.

## Test-only exception

`src/material.rs` tests may build a `HitRecord` struct literal. The ray-facing normal makes Metal's
absorbed-reflection branch reachable only through fuzz at grazing incidence, so the metal test needs
a record whose normal points along the ray; `HitRecord::new` always turns the normal against the ray
and cannot produce it. At release those test literals gain the union's `front_face`, `u` and `v`
fields. Do not convert that test to a constructor call that can no longer reach `None`.

## Later phase consequence (named, not settled here)

Under the union the record no longer carries an outward normal. plan-a's A2 glass must tell entering
from leaving through `front_face` (and `-normal` when it is false) instead of the outward normal and
the ray direction. plan-a's A2 detail owns that change.

## What each plan may rely on

- plan-b relies on B1's landed field set and 6-argument constructor, and on the record not being
  `Copy`.
- plan-a relies on its own material module and on the union constructor it defines for its branch.
- Both rely on the release applying the merge steps above; no plan branch imports the other's module.
