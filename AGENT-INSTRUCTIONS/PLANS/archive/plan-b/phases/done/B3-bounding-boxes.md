## Phase B3 - Bounding boxes (done)

**Frozen contract**

- `Aabb` in `src/aabb.rs` holds a `min` and a `max` corner. `Aabb::new` builds it from those
  corners. `Aabb::hit(ray, t_min, t_max)` is a slab test over the three axes and reports a hit only
  when the ray lies inside every slab for a distance within `t_min..t_max`.
- A ray outside a slab, a ray whose box lies behind it, and an empty interval all report no hit.
  A direction component of zero gives an infinite inverse, and a box with zero extent on one axis,
  such as a triangle whose vertices share one plane coordinate, accepts a ray that reaches it. The
  rejection comparison is a strict `>`.
- `Hittable` in `src/hittable.rs` requires `bounding_box(&self) -> Option<Aabb>`. `Sphere` boxes its
  center minus and plus its radius, `Triangle` boxes its three vertices, and `Plane` and
  `HittableList` return `None`.
- `HittableList::hit` tests an object's box against the current nearest limit before calling the
  object's `hit`, and calls `hit` only when the box is absent or hit. No box union, cache, default
  trait body or epsilon exists.
- The rendered PPM is byte-identical to the B2 head image. Shape hit geometry, `HitRecord`,
  `scene()`, `ray_colour`, `Camera`, `render`, `write_ppm`, `src/rng.rs`, the output format and
  `Cargo.toml` keep their B2 behavior.
- The comment above `mod plane` in `src/main.rs` reads `// The fixed scene contains no plane.`
  and names no plan or phase.
- Rendering stays deterministic and single-threaded, and no `unsafe` or dependency is introduced.

**Verified**

- Tests added in `src/aabb.rs`: `a_ray_hits_the_box`, `a_ray_beside_the_box_misses` and
  `a_ray_hits_a_flat_box`. No test was deleted.
- `cargo build`, `cargo test` (13 passed), `cargo clippy -- -D warnings`, `cargo fmt --check` and
  `git diff --check` pass at `08f98f5`.
- The rendered image is byte-identical to the B2 head image and reports a 200 by 100 Netpbm `P3`
  image whose header is `P3` then `200 100`.
