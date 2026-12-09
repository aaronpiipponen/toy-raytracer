# Shared design: plan-a (materials) and plan-b (geometry)

Settles the `HitRecord` shape both plans change. Implementation detail only; product behaviour is
unchanged. Plan-b's B1 already landed the face-side and texture fields; this note records the
settlement that plan-a A2 and the release follow.

## Target shape (merged tree)

`src/hittable.rs`:

```rust
pub struct HitRecord {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,      // always faces against the ray (plan-b B1)
    pub front_face: bool,  // true when the ray hits the front face (plan-b B1)
    pub u: f64,
    pub v: f64,
    pub material: Rc<dyn Material>, // plan-a A1
}

impl HitRecord {
    // The one construction site: derives normal/front_face from the outward normal and takes
    // the hitting object's material.
    pub fn new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64,
               material: Rc<dyn Material>) -> Self;
}
```

`HittableList` reads the nearest `t` without copying the record (plan-a A1's `as_ref()` form).
Materials stay shared as `Rc<dyn Material>`.

## What plan-a relies on

- `material` stays on the record; `Sphere::new` still takes its material.
- Glass and metal read the record only through `normal`, `front_face`, `u`, `v` and `material`.

## What plan-b relies on

- `HitRecord::new` keeps deriving `normal` against the ray and `front_face` from the outward
  normal; every shape builds its hit through it.
- `u` and `v` come from the shape.

## Who changes what

- **plan-b branch:** unchanged by this design; its B2/B3 shapes keep building records through
  `HitRecord::new` and gain a material only at the merge.
- **plan-a branch:** A2 writes glass against the outward normal it has today: it derives
  `entering = ray_in.direction.dot(hit.normal) < 0`, uses `n = hit.normal` when entering and
  `-hit.normal` when leaving for the refraction frame, and applies the same eta and Schlick math.
- **At the release merge:** the two records combine exactly as above; `HitRecord::new` gains the
  material argument; `Sphere::hit` takes plan-b B1's `HitRecord::new(ray, t, point, outward_normal,
  u, v, material)` construction and passes its material; plan-b's `Plane` and `Triangle` gain an
  `Rc<dyn Material>` field like `Sphere`, filled from the merged scene; and the glass's `entering`
  line becomes `hit.front_face` (with `n = hit.normal` always, since the merged normal already
  faces the ray). Keep both plans' test assertions: plan-b's `front_face`/`(u, v)` checks and
  plan-a's material and scattering checks. The glass math, eta choice and Schlick step do not
  change.
