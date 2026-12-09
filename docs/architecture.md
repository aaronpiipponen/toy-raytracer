# Program structure

The crate separates vectors, shapes, materials, the camera, the random generator, the PNG writer and the command line into modules.

## Modules

| Module | Contents |
| --- | --- |
| `src/main.rs` | The fixed scene, the render loop, image output and the command line |
| `src/vec3.rs` | `Vec3`, the `Colour` alias and vector arithmetic |
| `src/ray.rs` | `Ray`, an origin and a direction, and the point at a distance |
| `src/camera.rs` | `Camera`, a pinhole camera that returns a ray for a viewport point |
| `src/hittable.rs` | `HitRecord`, the `Hittable` trait and `HittableList`, the scene |
| `src/aabb.rs` | `Aabb`, an axis-aligned bounding box |
| `src/material.rs` | The `Material` trait, `Lambertian`, `Metal`, `Dielectric` and their helpers |
| `src/sphere.rs` | `Sphere` and its intersection |
| `src/plane.rs` | `Plane`, an infinite plane, and its intersection |
| `src/triangle.rs` | `Triangle` and its intersection |
| `src/png.rs` | `write_png`, `crc32` and `adler32` |
| `src/rng.rs` | `Rng`, the seeded xorshift64* generator |

## Data structures

`Vec3` holds three `f64` values, `x`, `y` and `z`. It implements addition, subtraction, negation, scalar multiplication, component-wise multiplication and scalar division. `Colour` is an alias for `Vec3`.

`Ray` holds an `origin` and a `direction`. Its `at` method returns `origin + direction * t`.

`HitRecord` holds the distance `t`, the hit `point`, the `normal`, the `front_face` flag, the texture coordinates `u` and `v`, and an `Rc<dyn Material>`. Its constructor derives `front_face` from `ray.direction.dot(outward_normal) < 0.0` and flips the outward normal when the ray hits the back face.

`Hittable` has `hit(ray, t_min, t_max)` and `bounding_box()`. `HittableList` holds `Vec<Box<dyn Hittable>>` and returns the nearest hit across its objects. Its own `bounding_box` returns `None`.

`Aabb` holds `min` and `max` corners. `Material` has one method, `scatter(ray_in, hit, rng)`, which returns `Option<(Colour, Ray)>`. `Lambertian` holds an `albedo`, `Metal` holds an `albedo` and a `fuzz`, and `Dielectric` holds a `refraction_index`.

`Settings` holds the resolved `width`, `height`, `samples`, `output` path and `Format`. `Format` is `Png` or `Ppm`.

## Algorithms

### Sphere intersection

`Sphere::hit` in `src/sphere.rs` computes:

```text
oc = ray.origin - center
a = ray.direction dot ray.direction
half_b = oc dot ray.direction
c = oc dot oc - radius * radius
discriminant = half_b * half_b - a * c
```

A negative discriminant returns `None`. The nearer root is `(-half_b - sqrt(discriminant)) / a`. When it is not strictly inside `t_min..t_max`, the farther root is tried, and a second miss returns `None`. The outward normal is `(point - center) / radius`. The texture coordinates are `u = phi / (2 * PI)` and `v = theta / PI`, where `theta = acos(-normal.y)` and `phi = atan2(-normal.z, normal.x) + PI`.

### Plane intersection

`Plane::hit` in `src/plane.rs` computes the denominator as `ray.direction dot normal`. A zero denominator returns `None`. The distance is `((point - ray.origin) dot normal) / denominator`. The normal is normalized. The texture axes use the x axis as a reference when `normal.x.abs() < 0.9`, and the y axis otherwise. `axis_u` is the unit cross product of the normal and the reference, and `axis_v` is the unit cross product of the normal and `axis_u`. The coordinates are the hit offset along each axis, wrapped with `rem_euclid(1.0)`.

### Triangle intersection

`Triangle::hit` in `src/triangle.rs` uses the Moller-Trumbore test:

```text
edge_ab = b - a
edge_ac = c - a
h = ray.direction cross edge_ac
determinant = edge_ab dot h
inverse = 1 / determinant
u = (ray.origin - a) dot h * inverse
q = (ray.origin - a) cross edge_ab
v = ray.direction dot q * inverse
t = edge_ac dot q * inverse
```

A determinant magnitude below `PARALLEL_EPSILON`, which is `1e-9`, returns `None`. The test rejects `u` outside 0..=1, `v` below 0, and `u + v` above 1. It then rejects `t` outside `t_min..t_max`. The outward normal is the unit cross product `edge_ab cross edge_ac`. The barycentric `u` and `v` are stored as the texture coordinates.

### Bounding box test

`Aabb::hit` in `src/aabb.rs` walks the three axes and carries `closest = t_min` and `farthest = t_max`. For a zero direction component, the origin must lie between `min` and `max` on that axis. Otherwise it computes `near = (min - origin) / direction` and `far = (max - origin) / direction`, swaps them when needed, raises `closest` to `near`, lowers `farthest` to `far`, and returns `false` when `closest > farthest`. A ray that passes every axis hits the box.

### Random numbers

`Rng::next_u64` in `src/rng.rs` is xorshift64*:

```text
state ^= state >> 12
state ^= state << 25
state ^= state >> 27
output = state * 0x2545F4914F6CDD1D
```

The multiply wraps. `Rng::new` stores `seed.max(1)`. `next_f64` returns `(next_u64() >> 11) as f64 / 2^53`, a value in 0..1.

### PNG encoding

`write_png` in `src/png.rs` writes the 8-byte signature and three chunks. The `IHDR` chunk carries the width, the height, bit depth 8, color type 2, and zero compression, filter and interlace methods. The single `IDAT` chunk carries the image data, and the `IEND` chunk is empty.

The `IDAT` data is a zlib stream that starts with `0x78 0x01`. The raw scanlines carry a zero filter byte before each row of three color bytes. The stream splits them into stored deflate blocks of at most 65535 bytes. Each block header carries the last-block flag, a 16-bit little-endian length and its one's complement. The stream ends with the big-endian Adler-32 of the raw data.

Every chunk carries the CRC-32 of its type and data. `crc32` uses the reflected polynomial `0xEDB88320`, starts at `0xFFFFFFFF` and inverts the result. `adler32` uses modulus 65521 and returns `(b << 16) | a`.

## Render loop

`render` in `src/main.rs` builds the scene and a camera with the image aspect ratio. It creates one `Rng` with `SEED`. It then iterates the rows from `height - 1` down to 0, and the columns from 0 to `width - 1`. Each pixel sums `samples` colors and divides by the sample count.

For each row the loop computes `percent = (rows_done + 1) * 100 / height` with integer division and prints it to standard error after a carriage return. The image is written after the last row.

## Where to change what

- The fixed scene is built by `scene()` in `src/main.rs`.
- The default width, height, sample count and output path are `DEFAULT_WIDTH`, `DEFAULT_HEIGHT`, `DEFAULT_SAMPLES` and `DEFAULT_OUTPUT` in `src/main.rs`.
- The random seed is `SEED` and the bounce limit is `MAX_BOUNCES`, both in `src/main.rs`.
- A material changes in its implementation in `src/material.rs`, with its scattering rule in `scatter`.
- A shape changes in its own module: `src/sphere.rs`, `src/plane.rs` or `src/triangle.rs`.
- The PNG encoding changes in `src/png.rs`, and the PPM writer is `write_ppm` in `src/main.rs`.

## Tests

Unit tests live in `#[cfg(test)]` modules beside the code they cover in `src/`. `tests/cli.rs` drives the built binary and checks that PNG and PPM renders agree on sampled pixels, that bad input is rejected without an image, and that the format comes from the extension unless `--format` sets it.
