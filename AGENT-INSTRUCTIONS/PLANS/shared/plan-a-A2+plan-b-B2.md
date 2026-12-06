# Shared design: plan-a A2 + plan-b B2

Pair: `plan-a-A2+plan-b-B2`. Leader: plan-b. Settled by both orchestrators.

The overlap is the hit record and its single construction site. A1 (materials) is done and fixes
`material: Rc<dyn Material>` on `HitRecord`; B1 (geometry) is done and fixes `front_face`, `u`, `v`,
the ray-facing `normal` and `HitRecord::new`. The merged code is their union.

## Target shared code (after the release merge)

`src/hittable.rs`:

```rust
pub struct HitRecord {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,        // always against the incoming ray
    pub front_face: bool,    // true when the ray met the outside
    pub u: f64,
    pub v: f64,
    pub material: Rc<dyn Material>,
}

impl HitRecord {
    pub fn new(
        ray: &Ray,
        t: f64,
        point: Vec3,
        outward_normal: Vec3,
        u: f64,
        v: f64,
        material: Rc<dyn Material>,
    ) -> Self;
}
```

- `HitRecord` does not derive `Copy` (it holds an `Rc`).
- `HitRecord::new` computes `front_face = ray.direction.dot(outward_normal) < 0.0`, flips the normal
  when the hit is on the back face, and is the only constructor. Every shape builds through it.
- Every shape holds `Rc<dyn Material>` and passes a clone: `Sphere`, `Plane`, `Triangle`.
- The `Material` trait stays as A1 landed in `src/material.rs`; `Dielectric` is one more implementor.
- `Dielectric` tells entering from leaving by `front_face` and uses the ray-facing `normal` for its
  cosine; it adds no second face flag.
- The fixed scene holds A1's three spheres plus B2's one triangle; the triangle gets a `Lambertian`
  material.

## Which plan changes what

plan-a, resolution `A2r` then `A2`:

1. `A2r` adopts B1's face-side record on plan-a's branch, on top of A1's material field:
   `front_face`, `u`, `v`, the ray-facing normal and `HitRecord::new`; it converts `Sphere`
   (including B1's latitude/longitude `u`, `v`) and the three `material.rs` tests to build through
   the constructor.
2. `A2` then adds `Dielectric` and the glass sphere, using `front_face` for entering/leaving and the
   ray-facing `normal` for the cosine.

plan-b, resolution `B2r` then `B2`:

1. `B2r` records the release-merge delta below. It adds no material module and does not copy
   plan-a's code.
2. `B2` implements `Plane` and `Triangle` on plan-b's branch against the face-side contract as it
   stands there: the existing 6-argument `HitRecord::new`, no material. `HitRecord` and `Sphere` stay
   untouched on plan-b's branch.

## What each plan may rely on

- plan-a may rely on B1's done `HitRecord::new` shape and on `A2r` bringing it into plan-a's branch.
- plan-b may rely on the release adding the material dimension at merge, because plan-b's branch has
  no `Material` type. It may not import, copy or re-implement plan-a's material module.

## Release merge resolution (plan-b's B2r records this)

When the branches meet, resolve to the target above: the union `HitRecord` and 7-argument
`HitRecord::new`; one `Sphere` with material and `u`/`v`; `Plane` and `Triangle` gain
`material: Rc<dyn Material>`, take it in `new`, and pass it to `HitRecord::new` (their tests and the
scene pass a material); the scene holds the three spheres and the triangle, the triangle with a
`Lambertian` material.
