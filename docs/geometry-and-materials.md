# Geometry and materials

This page describes hit records, shape intersection tests, bounding boxes, and material scattering at the level of the source files.

## Hit records

`src/hittable.rs` defines `HitRecord`. The fields are `t`, the distance along the ray, `point`, the hit position, `normal`, `front_face`, `u` and `v`, the texture coordinates, and `material`, an `Rc<dyn Material>`. The `u` and `v` fields carry an `allow(dead_code)` attribute in `HitRecord`, and no material reads the coordinates during scattering.

`HitRecord::new` applies one rule to every shape. The constructor sets `front_face` when the ray direction dotted with the outward normal is less than 0. The stored `normal` equals the outward normal on a front face and the negated outward normal on a back face, so the stored normal always points against the ray direction. A dot product of exactly 0 gives a back face and a negated normal.

## The Hittable trait and the scene list

`src/hittable.rs` defines the trait `Hittable` with two methods. `Hittable::hit` takes a `&Ray`, `t_min`, and `t_max`, and returns the nearest hit with `t` in the range `t_min..t_max`, or `None`. `Hittable::bounding_box` returns an `Option<Aabb>`, with `None` for a shape with no bounding box.

`HittableList` in `src/hittable.rs` holds boxed objects in a `Vec<Box<dyn Hittable>>`. The `hit` implementation for `HittableList` walks the objects in list order. The distance limit for each object is the closest hit found so far, or `t_max` before the first hit. When an object reports a bounding box, the list tests the ray against the box first and skips the object on a box miss. When the box test passes, or the object reports no box, the list calls the object `hit` method with the current limit and records a returned hit as the nearest hit.

The `bounding_box` implementation for `HittableList` folds the object boxes into one box by componentwise minimum and maximum. The fold returns `None` when any object returns `None`, and an empty list also returns `None` through the initial accumulator.

## Sphere

`src/sphere.rs` defines `Sphere` with `center`, `radius`, and `material`. The `hit` implementation in `src/sphere.rs` solves the ray sphere quadratic with `oc` equal to the ray origin minus the center, `a` equal to the direction dotted with itself, `half_b` equal to `oc` dotted with the direction, and `c` equal to `oc` dotted with itself minus the squared radius. A negative discriminant gives a miss. The roots are `(-half_b - root) / a` and `(-half_b + root) / a`. The first root outside the open range from `t_min` to `t_max` falls through to the second root, and two roots outside the range give a miss. Inclusive endpoints count as outside, because the tests compare with `<=` and `>=`.

The outward normal is the hit point minus the center, divided by the radius. Texture coordinates come from the outward normal with `theta` equal to `acos(-y)`, `phi` equal to `atan2(-z, x) + PI`, `u` equal to `phi / (2 × PI)`, and `v` equal to `theta / PI`. The bounding box spans the center plus or minus the radius on every axis. The tests in `src/sphere.rs` cover a center hit, a back face hit from inside, a miss beside the sphere, and the bounding box extents.

## Plane

`src/plane.rs` defines `Plane` with `point`, `normal`, `u_axis`, `v_axis`, and `material`. The constructor in `src/plane.rs` stores the point, normal, and material as given. The constructor picks the coordinate axis with the smallest absolute component of the normal, then sets `u_axis` to the unit cross product of the normal with that axis and `v_axis` to the unit cross product of the normal with `u_axis`.

The `hit` implementation in `src/plane.rs` computes the denominator as the ray direction dotted with the normal. A denominator of exactly 0 gives a miss, covering rays parallel to the plane. The distance `t` equals the point minus the ray origin dotted with the normal, divided by the denominator, and the open range test from `t_min` to `t_max` applies. Texture coordinates are the hit point relative to `point`, dotted with `u_axis` and `v_axis`, each taken modulo 1 with `rem_euclid(1.0)`, giving values in the range 0 to 1 exclusive at the top end. The outward normal passed to `HitRecord::new` is the stored plane normal. The `bounding_box` implementation returns `None`, and the tests in `src/plane.rs` cover modulo texture coordinates, a front face hit, a parallel miss, and the `None` bounding box.

## Triangle

`src/triangle.rs` defines `Triangle` with vertices `v0`, `v1`, and `v2`, plus `material`. The `hit` implementation in `src/triangle.rs` forms `edge1` and `edge2` from `v0`, then computes `pvec` as the ray direction crossed with `edge2` and `det` as `edge1` dotted with `pvec`. A determinant of exactly 0 gives a miss. The barycentric coordinate `u` must lie in the range 0 to 1 inclusive. The second barycentric coordinate `v` must satisfy `v >= 0` and `u + v <= 1`. The distance `t` then passes the same open range test as the other shapes.

The outward normal is `edge1` crossed with `edge2`, normalized with `unit()`. The texture coordinates stored in the hit record are the barycentric pair `(u, v)`. The bounding box spans the componentwise minimum and maximum of the three vertices. The tests in `src/triangle.rs` cover barycentric coordinates on an interior hit, a miss outside the triangle, and the bounding box extents.

## Axis-aligned bounding boxes

`src/aabb.rs` defines `Aabb` with `minimum` and `maximum` points. The `hit` method in `src/aabb.rs` runs a slab test over the three axes in the order x, y, and z. A direction component of exactly 0 requires the ray origin component to lie between the slab minimum and maximum inclusive, and the axis then leaves the interval unchanged. A nonzero direction computes the two slab crossing distances, swaps them when the inverse direction is negative, intersects the result with the current interval by taking the maximum of the lower bounds and the minimum of the upper bounds, and returns `false` when the interval becomes empty. Equality of the bounds leaves the interval valid and the test continues. The test in `src/aabb.rs` covers a ray through the box and a ray beside the box.

The infinite plane is the exception in the box system. `Plane::bounding_box` returns `None`, so `HittableList::hit` performs no box test for a plane and always calls the plane intersection code. A list that contains a plane reports `None` from `HittableList::bounding_box`, by the fold rule in `src/hittable.rs`.

## Module declarations and scene composition

`src/main.rs` declares the `plane` and `triangle` modules with an `allow(dead_code)` attribute on each module declaration. The `scene` function in `src/main.rs` builds four spheres and no plane or triangle. The four spheres are a Lambertian sphere at `(0, 0, -1)` with radius 0.5 and albedo `(0.7, 0.3, 0.3)`, a large Lambertian sphere at `(0, -100.5, -1)` with radius 100 and albedo `(0.8, 0.8, 0.8)`, a Metal sphere at `(0.85, -0.25, -1.3)` with radius 0.25, albedo `(0.8, 0.8, 0.8)`, and fuzz 0.3, and a Dielectric sphere at `(-1, 0, -1)` with radius 0.5 and refractive index 1.5.

## The Material trait

`src/material.rs` defines the trait `Material` with one method. `Material::scatter` takes `&self`, `ray_in` as a `&Ray`, `hit` as a `&HitRecord`, and `rng` as a `&mut Rng`. The return type is `Option<(Colour, Ray)>`, holding the attenuation color and the scattered ray, with `None` for absorption. The renderer in `src/main.rs` treats `None` as black.

The helper `random_unit_vector` in `src/material.rs` draws points with components in the range -1 to 1 from `rng.next_f64()`. A draw passes when the squared length is greater than 1e-12 and at most 1, and the helper returns the unit form of an accepted point. The helper `reflect` in `src/material.rs` computes `v - n × (2 × v.dot(n))` componentwise as vector subtraction and scalar multiplication.

### Lambertian

`Lambertian` in `src/material.rs` stores an `albedo` color. The `scatter` implementation returns `Some((albedo, Ray))` on every call. The scattered ray starts at `hit.point` with direction `hit.normal + random_unit_vector(rng)`. The incoming ray argument carries an underscore prefix in the signature and plays no part in the result. The test `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface` in `src/material.rs` checks the albedo, the origin, and a positive normal dot product for three draws from a generator seeded with 7.

### Metal

`Metal` in `src/material.rs` stores `albedo` and `fuzz`, with the fuzz factor documented in the range 0 to 1. The constructor `Metal::new` stores both values as given, with no clamping in the constructor. The `scatter` implementation reflects the unit incoming direction about `hit.normal` and adds `random_unit_vector(rng)` times `fuzz`. A scattered direction with a dot product against `hit.normal` less than or equal to 0 returns `None`. Every other result returns `Some((albedo, Ray))` from `hit.point`. The tests in `src/material.rs` cover exact reflection at fuzz 0 and absorption of an into-surface reflection.

### Dielectric

`Dielectric` in `src/material.rs` stores `ior`, documented as greater than 1, and the constructor stores the value as given. The `scatter` implementation sets attenuation to `(1, 1, 1)` on every call and always returns `Some`. The refraction ratio is `1 / ior` on a front face and `ior` on a back face. The implementation computes `cos_theta` as the negated unit direction dotted with `hit.normal`, capped at 1 with `min`, and `sin_theta` as the square root of one minus the squared cosine. Total internal reflection applies when the refraction ratio times `sin_theta` is greater than 1.

The reflection choice also applies when the Schlick value from `schlick` in `src/material.rs` is greater than a draw from `rng.next_f64()`. The Schlick helper computes `r0` as `(1 - ratio) / (1 + ratio)`, squares `r0`, and returns `r0 squared + (1 - r0 squared) × (1 - cosine) to the power 5`. All other calls refract through `refract` in `src/material.rs`. The `refract` helper computes a perpendicular part by adding the unit direction to the normal times `cos_theta` and scaling by the ratio, then a parallel part along the negated normal with magnitude from the square root of the absolute value of `1 - perp.dot(perp)`. The tests in `src/material.rs` cover refraction toward the normal on entry, refraction away from the normal on exit, and reflection inside the material at a shallow angle.
