# Release merge delta: plan-a A2 + plan-b B2

Pair `plan-a-A2+plan-b-B2`. Leader: plan-b. Shared design:
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`.

## plan-b before the merge

On branch `plan-b`, `src/hittable.rs` holds one `HitRecord` with the fields `t`, `point`, `normal`,
`front_face`, `u` and `v`. The record derives `Clone`, `Copy` and `Debug`. Its normal always points
against the incoming ray, and `front_face` records the side the ray met.

`HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64)` takes six
arguments and no material. It computes `front_face = ray.direction.dot(outward_normal) < 0.0`, flips
the outward normal on a back-face hit, and is the only constructor. `HittableList::hit` reads the
nearest distance with `nearest.map_or(t_max, |hit| hit.t)`, which reads the record by value.

`src/sphere.rs` holds `Sphere { pub center: Vec3, pub radius: f64 }` and
`Sphere::new(center: Vec3, radius: f64)`. `Sphere::hit` derives latitude and longitude (u, v) from
the outward normal and builds its record through the six-argument `HitRecord::new`.

B2's `Plane` and `Triangle`, in `src/plane.rs` and `src/triangle.rs`, take the six-argument record
and hold no material. `Plane::new(point, normal)` stores a unit normal. `Triangle::new(a, b, c)`
takes three vertices. Both `hit` implementations end in a six-argument `HitRecord::new` call with
their (u, v).

## Target shared code

`src/hittable.rs` after the release merge:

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

`HitRecord` does not derive `Copy` because it holds an `Rc`. `HitRecord::new` computes
`front_face = ray.direction.dot(outward_normal) < 0.0`, flips the normal for a back-face hit, and is
the only constructor. Every shape builds through it. This code is identical to the shared design.

B3's bounding boxes stay. The `Hittable` trait keeps its required
`bounding_box(&self) -> Option<Aabb>`, `HittableList::hit` keeps the box-before-object check, and
`HittableList::bounding_box` returns `None`.

## Merge edits

### `src/hittable.rs`

Take plan-a's `use std::rc::Rc;` and `use crate::material::Material;`, the `material: Rc<dyn
Material>` field and the material doc. Add B1's `front_face`, `u` and `v` fields and the material
field. Write the seven-argument constructor above. Remove every derive. Keep B3's `use
crate::aabb::Aabb;`, the required `bounding_box` method on `Hittable`, the box-before-object check in
`HittableList::hit` and `HittableList::bounding_box` returning `None`. Change `HittableList::hit` to
plan-a's `nearest.as_ref().map_or(t_max, |hit| hit.t)`.

### `src/sphere.rs`

Keep one `Sphere` with `pub center: Vec3`, `pub radius: f64` and `pub material: Rc<dyn Material>`,
and `pub fn new(center: Vec3, radius: f64, material: Rc<dyn Material>)`. `hit` keeps B1's latitude
and longitude (u, v) and ends:

```rust
Some(HitRecord::new(ray, t, point, outward_normal, u, v, Rc::clone(&self.material)))
```

Keep B3's `bounding_box` returning `Some(Aabb)` around `center - radius..center + radius`.

### `src/plane.rs` and `src/triangle.rs`

These are B2's files. Add `use std::rc::Rc;` and `use crate::material::Material;` beside B2's
`hittable`, `ray` and `vec3` imports. Add `pub material: Rc<dyn Material>` to `Plane` and to
`Triangle`, take `material` as the last argument of each `new`, and pass `u`, `v` and
`Rc::clone(&self.material)` to `HitRecord::new`. Keep B3's `bounding_box`: `Plane` returns `None`,
and `Triangle` returns the min/max box of its three vertices. Their tests import
`crate::material::Lambertian`, `crate::vec3::Colour` and `std::rc::Rc`, pass an `Rc<dyn Material>` (a
`Lambertian`) to `new`, and keep their `front_face` and (u, v) assertions.

### `src/vec3.rs`

Keep B2's removal of the plan comment and the `#[allow(dead_code)]` above `cross`.

### `src/main.rs`

Use plan-a's `src/main.rs` as the base. Keep `use std::rc::Rc;`, `use material::{Lambertian,
Metal};`, `use rng::Rng;`, `SEED`, `MAX_BOUNCES`, `ray_colour`, `sky_colour`, `render`, `to_byte`,
`write_ppm` and the test module. Keep `mod aabb;` and B3's box-before-object traversal.
Delete plan-b's `the_center_pixel_shows_the_sphere_facing_the_camera`, which asserts the normal
colouring that the material loop replaces. Keep only `the_top_row_is_sky`.
Add `#[allow(dead_code)] mod plane;` when the scene holds no plane, add `mod triangle;`
and `use triangle::Triangle;`. Add B2's triangle to `scene()` with a `Lambertian`:

```rust
world.add(Box::new(Triangle::new(
    Vec3::new(-1.6, 0.2, -2.0),
    Vec3::new(1.6, 0.2, -2.0),
    Vec3::new(0.0, 1.6, -2.0),
    Rc::new(Lambertian::new(Colour::new(0.2, 0.6, 0.3))),
)));
```

### `AGENT-INSTRUCTIONS/LOCAL/project.md`

The repository map names both plans' modules: `material.rs` with the `Material` trait and its
implementors, `aabb.rs`, `plane.rs` and `triangle.rs`.

## After the merge

Run `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` and `git diff
--check`. Run the rendered-image gate: the scene shows the three spheres, the triangle and the sky.
Confirm by grep that every struct-literal `HitRecord {` sits inside `HitRecord::new`.

## Must not

- Add no material module and no material code from plan-b.
- Add no second hit record, constructor or face flag.
- Change no plan-b branch code in this phase.
- B2 keeps the six-argument constructor until the merge.
- Copy no plan-a file into plan-b.
