# Shared design - pair plan-a-A2+plan-b-B2

Settled between the plan-b orchestrator (leader) and the plan-a orchestrator. plan-b leads because
B1 is landed on `plan-b`; plan-a adapts its A1 material record to it. Each plan reaches this design
with its own code on its own branch; the release merges both by this text.

## Target shape of the shared code

`src/hittable.rs`:

```rust
pub struct HitRecord {
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
    pub front_face: bool,
    pub u: f64,
    pub v: f64,
    pub material: Rc<dyn Material>,
}
```

- No `derive` on the record: it is not `Copy` and not `Clone`.
- `normal` always faces against the ray. `front_face` records that the ray met the outward side.
  `u` and `v` are the texture coordinates. `material` is the hit object's material.
- The sole constructor is
  `HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64, material: Rc<dyn Material>) -> Self`.
  It sets `front_face = ray.direction.dot(outward_normal) < 0.0`, negates `outward_normal` for a
  back-face hit, and writes all seven fields. No struct literal exists anywhere else.
- `HittableList::hit` reads the nearest distance through
  `nearest.as_ref().map_or(t_max, |hit| hit.t)`.

Every `Hittable` carries its own material and passes `Rc::clone` to the constructor:
`Sphere::new(center, radius, material)`, `Plane::new(point, normal, material)`,
`Triangle::new(a, b, c, material)`.

`Material::scatter` always sees the ray-facing `normal` and `front_face`. A material that needs the
outward side, glass, decides from `front_face` and never re-derives the side from the normal's sign.

## Which plan changes what

- **plan-b, B2r then B2.** B1's record and constructor stay exactly as landed. B2r changes no
  source and records this design; the material cannot exist on this branch. B2 adds `src/plane.rs`
  and `src/triangle.rs` with geometry-only constructors (`Plane::new(point, normal)`,
  `Triangle::new(a, b, c)`) and the one scene triangle, all built through the six-argument
  `HitRecord::new`. Only the release appends the material.
- **plan-a, A2r then A2.** A2r ports B1's contract onto plan-a with the material appended: the
  seven fields, the seven-argument sole constructor, `Sphere::hit` computing `u, v` from the
  outward normal (`phi / (2.0 * PI)`, `theta / PI`) and calling the constructor, the borrowing
  `map_or`, and the no-derive record. A2r carries B1's two record tests (back-face, texture
  coordinates) and adds `assert!(hit.front_face)` to the existing near-hit test. Until a field is
  read outside tests it keeps B1's `#[allow(dead_code)]` so `cargo clippy -- -D warnings` stays
  clean; `u` and `v` keep it, `point` needs none because the materials read it. A1's
  metal-absorption test is reworked through the constructor, because the ray-facing normal means a
  bare reflection never points into the surface; A2r adapts the other material tests' record
  construction the same way. A2 then implements glass directly against the final record, so its
  tests and rendered check run on plan-a's branch under the merged convention.
- **release merge.** Keep plan-a's `hittable.rs`, `sphere.rs` and `HittableList::hit` (the
  superset); take plan-b's `plane.rs`, `triangle.rs`, the `Vec3::cross` cleanup and the scene
  triangle. Add a material argument to `Plane::new` and `Triangle::new` and to the two shape tests,
  pass `Rc::clone` at their `HitRecord::new` calls, give the scene triangle
  `Rc::new(Lambertian::new(Colour::new(0.2, 0.7, 0.3)))` (Lambertian green, clearly visible and
  distinct from the red-brown centre sphere), and keep one copy of the duplicated record tests.
  Keep plan-b's `bounding_box` addition from B3.

## What each may rely on

- **plan-b:** the six-argument `HitRecord::new` and the record fields `t`, `point`, `normal`,
  `front_face`, `u`, `v` until the release merge.
- **plan-a:** the seven-argument `HitRecord::new`, a ray-facing `normal`, `front_face`, and a
  material on every hit.
