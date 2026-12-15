# Geometry

The scene holds spheres, planes and triangles, and every hit records a face side
and texture coordinates.

## The hit record

`HitRecord` in `src/hittable.rs` holds `t`, `point`, `normal`, `front_face`,
`u`, `v` and the hit object's `material`, shared as `Rc<dyn Material>`.
Every shape builds its record through `HitRecord::new(ray, t, point,
outward_normal, u, v, material)`.
The constructor sets `front_face` from the sign of the ray direction against
the outward normal, and stores the normal facing against the ray.
It is the only constructor, so the normal convention cannot drift between shapes.

## Texture coordinates

Every hit records `(u, v)` in 0..=1.

- Spheres use latitude and longitude of the outward normal: `theta =
  (-normal.y).acos()`, `phi = (-normal.z).atan2(normal.x) + PI`, `u = phi /
  (2 * PI)`, `v = theta / PI`. Because they come from the outward normal, a
  front-face and a back-face hit of the same point agree.
- Planes use the hit point's position along two axes in the plane, taken modulo
  1 with `rem_euclid`.
- Triangles use the Moller-Trumbore barycentric coordinates `u` and `v`; the
  third coordinate is `w = 1 - u - v`.

## Spheres

`Sphere` in `src/sphere.rs` holds a centre, a radius and a material.
Its hit test solves the ray-sphere quadratic and takes the nearest root inside
the `t` range.

## Planes

`Plane` in `src/plane.rs` is infinite, defined by a point, a normal and a
material; the normal is normalized in `Plane::new`.
A ray parallel to the plane misses.
The two texture axes are an arbitrary vector not parallel to the normal crossed
with the normal, and the normal crossed with that result.
An infinite plane has no bounding box and is always tested.

## Triangles

`Triangle` in `src/triangle.rs` holds three vertices and a material.
Its hit test is the Moller-Trumbore algorithm, which also yields the
barycentric coordinates used as `(u, v)`.
The outward normal is the normalized cross product of its two edge vectors.

## Bounding boxes

`Aabb` in `src/hittable.rs` holds a minimum and a maximum corner.
Its `hit` method is the slab test over the three axes.
A sphere reports the box from centre minus radius to centre plus radius.
A triangle reports the component-wise minimum and maximum of its vertices; a
flat triangle has a zero-thickness box on one axis.
`Hittable::bounding_box` returns `None` for shapes with no finite box, such as
an infinite plane.
`Aabb::union` returns the smallest box containing two boxes.

## The scene list

`HittableList` holds every object.
Before testing an object it tests the object's bounding box, when the object
has one, and skips the object on a box miss.
A list's own bounding box encloses every box its members report, and is `None`
when any member has no box or the list is empty.
