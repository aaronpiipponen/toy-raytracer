# Geometry

How the scene stores shapes, reports a hit, and skips objects a ray cannot reach.

## The hit record

`HitRecord` in `src/hittable.rs` carries:

- `t`, the distance along the ray;
- `point`, the hit position;
- `normal`, which always points against the incoming ray;
- `front_face`, whether the ray hit the outward side;
- `u` and `v`, texture coordinates in 0..=1;
- `material`, the `Rc<dyn Material>` the surface scatters with.

Every shape builds its record through `HitRecord::new(ray, t, point, outward_normal, u, v,
material)`. The constructor compares the ray direction with the outward normal, sets `front_face`,
and flips the normal when the ray hits the back face.

## Spheres

`Sphere` holds a centre, a radius and a material. `Sphere::hit` solves the quadratic for the ray and
keeps the nearer root inside `t_min..t_max`, falling back to the farther root. Texture coordinates
come from the outward normal:

```text
theta = acos(-normal.y)
phi = atan2(-normal.z, normal.x) + PI
u = phi / (2 * PI)
v = theta / PI
```

The top has `v = 1` and the bottom has `v = 0`. A front-face and back-face hit of the same point
therefore agree on `u` and `v`.

## Planes

`Plane` holds a point and a normalized normal. A ray parallel to the plane misses. Otherwise the
plane solves for `t` where the ray crosses it. Two unit axes are built in the plane from the normal
and a helper axis; `u` and `v` are the hit point along those axes modulo 1.

## Triangles

`Triangle` holds three vertices and a material and uses the Möller-Trumbore intersection. `u` and `v`
are the barycentric coordinates of the two edges from the first vertex; the third is `1 - u - v`.
The outward normal is `(b - a) x (c - a)`, normalized. Triangles are hit from either side.

## Bounding boxes

`Aabb` holds a minimum and a maximum corner and tests a ray with the slab method. A flat box, such
as a triangle's box, is valid: a ray that reaches its single plane counts as a hit. Spheres and
triangles report a box; an infinite plane reports `None`.

`HittableList` holds the scene. For each object it first tests the object's box against the current
`t_min..t_max`, and only calls the object when the box is crossed. A list's own box is the union of
every box its members report, so a list that contains only infinite planes has no box.

## The scene

`scene()` in `src/main.rs` adds, in order:

1. a red-brown diffuse sphere at the centre;
2. a light grey diffuse ground plane at `y = -0.5`;
3. a small grey metal sphere resting on the ground to the right;
4. a small glass sphere resting on the ground to the left;
5. a teal diffuse triangle behind the spheres, with its base on the ground.

See `/docs/rendering.md` for how the scene is sampled and `/docs/materials.md` for what each
material does.
