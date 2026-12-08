# Shared design: plan-a (materials) and plan-b (geometry)

Settled 2026-12-08 for the hit record both plans share. No coordinator ran this pair; the shape below
is taken from `docs/requirements.md` item 7 and the geometry plan's detailed phase B1, and is the one
copy both plans and the release read.

## Target shape of the shared code

`HitRecord` in `src/hittable.rs`:

- `t: f64`, `point: Vec3`, `normal: Vec3`, `material: Rc<dyn Material>`, `front_face: bool`,
  `u: f64`, `v: f64`.
- `normal` always points against the ray. `front_face` is true when the ray hit the outside:
  `ray.direction.dot(outward_normal) < 0.0`. `u` and `v` are texture coordinates in 0..=1.
- The only constructor is `HitRecord::new(ray, t, point, outward_normal, material, u, v)`, which
  derives `front_face` and the ray-facing `normal` from the shape's own outward normal.
- `HitRecord` is not `Copy`.

## Who changes what

- plan-b B1 adds `front_face`, `u`, `v` and `HitRecord::new`, and fills the sphere's (u, v). Its
  branch has no `material` field.
- plan-a A2 adds `front_face` on its branch and makes `normal` face the ray in `Sphere::hit`; it does
  not add `u`, `v` or a constructor. Its `Dielectric` reads `front_face` and the ray-facing `normal`.
- The release merges both. Where the struct, constructor and `Sphere::hit` text conflict, the merged
  form is the target shape above: B1's fields, (u, v) and constructor plus plan-a's `material` field,
  with `material` passed to the constructor.

## What each may rely on

- plan-a's `Dielectric` never re-derives the face side from `hit.normal`; it uses `hit.front_face`.
- plan-b B1 neither adds nor reads `material`; on its branch `HitRecord::new` has no material
  parameter, and the release merge adds it.
- Neither branch adds a second constructor or a second face-side computation.
