# Shared design: plan-a A2 + plan-b Z1

Settled 2026-12-08. The target shape of the merged hit record, shapes and scene, and how glass
consumes it. Each plan reaches it on its own branch; the release merges both and resolves the
textual conflicts by this design. No commits move between plan branches.

## Target merged HitRecord (`src/hittable.rs`)

- `pub struct HitRecord { pub t: f64, pub point: Vec3, pub normal: Vec3, pub front_face: bool, pub u: f64, pub v: f64, pub material: Rc<dyn Material> }`, and it is not `Copy`.
- `normal` always points against the ray. `front_face` is true when the ray hit the outward face.
  `u` and `v` are texture coordinates in 0..=1. `material` is the hit object's shared material.
- The only constructor is
  `HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64, material: Rc<dyn Material>) -> Self`.
  It sets `front_face = ray.direction.dot(outward_normal) < 0.0`, uses `outward_normal` on the front
  face and `-outward_normal` otherwise, and stores every field. No shape builds a struct literal.
- In the merged record only `u` and `v` carry `#[allow(dead_code)]`, because no product reader
  consumes them. `front_face` is read by `Dielectric`, `point` by the bounce loop and `material` by
  `ray_colour`, so none of those carries the attribute in the merged code. On plan-b's branch alone
  `front_face` has no reader yet and keeps the attribute; the release takes plan-a's record, where
  `Dielectric` reads it and the attribute is absent.
- `HittableList::hit` reads the nearest `t` through a borrow (`nearest.as_ref().map_or(...)`), as
  plan-a A1 landed.

## Target shapes

- `Sphere { center, radius, material }`. Its hit computes the unit outward normal and latitude and
  longitude `(u, v)` and calls the constructor with `Rc::clone(&self.material)`.
- `Plane { point, normal, material }`, created by `Plane::new(point, normal, material)`, which scales
  the normal to unit length. Its hit computes in-plane `(u, v)` modulo 1 and calls the constructor.
- `Triangle { a, b, c, material }`, created by `Triangle::new(a, b, c, material)`. Its hit computes
  barycentric `(u, v)` and calls the constructor. It stays two-sided.
- No shape computes `front_face` or flips the normal itself.

## Glass contract (`src/material.rs`)

- `Dielectric { refractive_index: f64 }` implements `Material`. It uses `hit.front_face` to choose
  the refraction ratio (`1/ir` entering, `ir` leaving) and `hit.normal`, which always points against
  the ray, as the frame for reflection and refraction: Snell's law with total internal reflection,
  and Schlick's approximation for the reflection choice (requirement 4). It derives no outward normal
  and adds no face flag of its own.
- A2g places the glass sphere so that it intersects neither the centre sphere, the ground sphere,
  the metal sphere, nor the triangle, and verifies the placement in the rendered image.

## Target merged scene (`src/main.rs`)

- Plan-a's material scene: the centre diffuse sphere `(0.7, 0.3, 0.3)`, the ground diffuse sphere
  `(0.8, 0.8, 0.8)`, the metal sphere `(0.8, 0.8, 0.8)` with fuzz 0.3 at `(0.85, -0.25, -1.3)` with
  radius 0.25, plus A2g's glass sphere.
- Plan-b's triangle with vertices `(-1.6, -0.4, -1.0)`, `(-0.8, -0.4, -1.0)` and
  `(-1.2, 0.4, -1.0)`, carrying `Lambertian(Colour::new(0.4, 0.4, 0.8))`. The plane is not placed in
  the scene.
- Plan-a's render loop, `sky_colour`, `SEED`/`MAX_BOUNCES`, gamma in `to_byte`, and a bare
  `mod rng;`, as the `plan-a-A2+plan-c-C3` design already states.

## Which plan changes what

- **plan-b.** No shared-code change: B1's face, ray-facing normal and `(u, v)` shape is authoritative.
  Its held phase becomes `Z1r`, the closing survey re-detailed after this settlement, and `Z1` is
  marked not applicable. The survey confirms the record matches this design and reports the material
  field as release work.
- **plan-a.** Its glass resolution phase `A2g` (`phases/A2g-glass.md`; `A2r` is already assigned)
  converges plan-a's `hittable.rs`, `sphere.rs` and scene to the target, which duplicates B1's
  face-side work, and adds `Dielectric` and the glass sphere. A1's material tests that build a
  `HitRecord` literal adapt to the constructor; `hit_with_material` builds through
  `HitRecord::new`. A1's zero-fuzz metal-absorption test expressed a back-side hit that a ray-facing
  normal cannot produce, so A2g adapts it to a reachable fuzz case or deletes it as covering a case
  that no longer exists, without adding a test function. The only new tests are the glass ones,
  within A2's cap. `A2` is marked not applicable once `A2g` is detailed.

## Release resolution (merge, not branch work)

Take plan-a's `hittable.rs` and `sphere.rs`, which already carry `front_face`, `u`, `v`, `material`
and the seven-argument constructor, and keep plan-b's `sphere.rs` test set with a material argument
added to each construction. Then:

- `src/plane.rs`: add `pub material: Rc<dyn Material>`; make the constructor
  `Plane::new(point, normal, material)`; make `hit` pass `Rc::clone(&self.material)` as the seventh
  argument. Its test constructs the plane with `Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8)))`.
- `src/triangle.rs`: add `pub material: Rc<dyn Material>`; make the constructor
  `Triangle::new(a, b, c, material)`; make `hit` pass `Rc::clone(&self.material)`. Its tests construct
  the triangle with `Rc::new(Lambertian::new(Colour::new(0.4, 0.4, 0.8)))`; the two-sided hit still
  records `front_face` through the constructor.
- `src/main.rs`: keep plan-b's `mod aabb;`, `#[allow(dead_code)] mod plane;` and `mod triangle;`, and
  add the triangle to plan-a's `scene()` with the material above. `mod rng;` is bare. Drop plan-b's
  `the_scene_shows_a_triangle_left_of_the_sphere`, because the flat normal colouring it asserts no
  longer exists; the triangle stays in the scene. Keep plan-a's render tests.
- The merge adds no test function.

## Out of scope of this pair

The output plan's PNG, command line and progress line are unchanged here; the
`plan-a-A2+plan-c-C3` design owns the render seam.
