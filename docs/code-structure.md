# Code structure

Each module owns one concept, and the main module owns the scene, the render loop, the output dispatch, and the command line.

## Module responsibilities

| File | Responsibility |
| --- | --- |
| `/src/main.rs` | Scene construction, render loop, ray color loop, byte conversion, PPM writing, argument parsing, and program entry |
| `/src/vec3.rs` | Three component vectors for points, directions, and colors, with arithmetic operations |
| `/src/ray.rs` | A ray origin and direction, with point evaluation at a parameter value |
| `/src/camera.rs` | A pinhole camera at the origin with a viewport of height 2 |
| `/src/hittable.rs` | Hit records, the hittable trait, and the scene list with bounding box pretests |
| `/src/material.rs` | The material trait and the diffuse, metal, and glass materials |
| `/src/aabb.rs` | Axis-aligned bounding boxes and the slab ray box test |
| `/src/sphere.rs` | Spheres with quadratic ray intersection and latitude longitude texture coordinates |
| `/src/plane.rs` | Infinite planes with planar ray intersection and modulo texture coordinates |
| `/src/triangle.rs` | Triangles with barycentric ray intersection and barycentric texture coordinates |
| `/src/png.rs` | PNG writing with one IDAT chunk and stored deflate blocks |
| `/src/rng.rs` | A seeded xorshift64 star generator with floats in the range 0 to 1 |

## Main module

`/src/main.rs` declares every module. The `plane` module declaration carries an allow dead code attribute because the fixed scene in `/src/main.rs` `scene` contains spheres and a triangle and contains no plane.

The function `/src/main.rs` `scene` builds the fixed scene as a hittable list. The function adds a red diffuse sphere, a grey diffuse ground sphere, a metal sphere, a green diffuse triangle, and a glass sphere, in the order described on the rendering page. The constants in `/src/main.rs` set the defaults for width, height, samples, output path, seed, and bounce limit.

The function `/src/main.rs` `render` owns the render loop. The function creates the scene and the camera, seeds the generator, visits rows from the last row index down to zero, jitters each sample inside the pixel, averages the sample colors, and reports each finished row on standard error.

The function `/src/main.rs` `ray_colour` owns the bounce loop. The function tests hits with t in the range 0.001 to infinity, multiplies scattered attenuation into the accumulated color, returns black for an absorbed ray and for bounce limit exhaustion, and returns the accumulated color times the sky color for a miss. The function `/src/main.rs` `sky_colour` computes the sky gradient from the unit direction.

The function `/src/main.rs` `to_byte` converts one channel to a byte with clamping, square root gamma correction, scaling by 255.999, and truncation. The function `/src/main.rs` `write_ppm` writes the P3 header and one text line per pixel.

The functions `/src/main.rs` `parse_args`, `/src/main.rs` `parse_dimension`, and `/src/main.rs` `resolve_format` own command line parsing and validation. The function `/src/main.rs` `run` renders, encodes into a byte vector, and writes the output file. The function `/src/main.rs` `main` maps a parse error to exit code 2 with a usage line and a run error to exit code 1.

## Geometry modules

### Vectors and rays

`/src/vec3.rs` `Vec3` stores x, y, and z components as f64 values. The type provides dot and cross products, length, and unit scaling, plus addition, subtraction, negation, multiplication by a scalar, component multiplication, and division by a scalar. `/src/vec3.rs` `Colour` is a type alias for `Vec3`, with components in the range 0 to 1 by convention in the doc comment.

`/src/ray.rs` `Ray` stores an origin and a direction. `/src/ray.rs` `Ray::at` returns the point at a parameter value t along the ray.

### Camera

`/src/camera.rs` `Camera::new` builds a viewport with height 2 and width equal to the aspect ratio times the height. The origin is the point (0, 0, 0). The lower left corner offset subtracts half the horizontal and vertical vectors and one unit along z from the origin. `/src/camera.rs` `Camera::ray` returns the ray from the origin through the viewport point at coordinates u and v in the range 0 to 1.

### Hit records and the scene list

`/src/hittable.rs` `HitRecord` carries the fields `t`, `point`, `normal`, `front_face`, `u`, `v`, and `material`. The field `material` holds a reference counted trait object. The constructor `/src/hittable.rs` `HitRecord::new` sets `front_face` from the sign of the dot product of the ray direction with the outward normal and flips the normal when the ray hits a back face, so `normal` always points against the ray.

The trait `/src/hittable.rs` `Hittable` declares `hit` for the nearest hit with t in a caller range and `bounding_box` for an axis-aligned bounding box or `None` for an unbounded object. The struct `/src/hittable.rs` `HittableList` holds boxed hittable objects in insertion order. The `hit` implementation in `/src/hittable.rs` `HittableList` narrows the test limit to the nearest hit distance, tests a present bounding box before the object, skips the object on a bounding box miss, and tests an object with no bounding box in every case. The `bounding_box` implementation combines object boxes with `/src/aabb.rs` `Aabb::surrounding` and returns `None` when an object box is `None`, through the early return on the option value.

### Bounding boxes

`/src/aabb.rs` `Aabb` stores minimum and maximum corners. `/src/aabb.rs` `Aabb::surrounding` returns the smallest box containing two boxes, component by component. `/src/aabb.rs` `Aabb::hit` runs a slab test over the three axes, narrows the t range per axis, rejects a zero direction component with an origin outside the slab, and returns false when the narrowed range becomes empty.

### Shapes

`/src/sphere.rs` `Sphere` stores a center, a radius, and a material. The `hit` implementation solves the quadratic for the ray and sphere, rejects a negative discriminant, tries the near root and then the far root against the t range, and builds a hit record with the outward normal from the hit point minus the center, divided by the radius. Texture coordinates come from latitude and longitude of the outward normal. The `bounding_box` implementation returns the center offset by the radius on each axis.

`/src/plane.rs` `Plane` stores a point, a normal, and a material. The `hit` implementation normalizes the normal, rejects a direction with an absolute dot product under 1e-12 against the normal, computes t from the point offset, and rejects t outside the caller range. Texture coordinates are the hit point offsets along two axes constructed in the plane, reduced modulo 1 with `rem_euclid`. The `bounding_box` implementation returns `None`, and the plane module is dead code in the binary through the attribute in `/src/main.rs`. Tests and the scene list test in `/src/hittable.rs` exercise the type.

`/src/triangle.rs` `Triangle` stores three vertices and a material. The `hit` implementation uses determinant and barycentric tests, rejects a determinant with an absolute value under 1e-12, rejects barycentric coordinates outside the triangle, and rejects t outside the caller range. Texture coordinates are the barycentric coordinates. The outward normal is the unit cross product of the edges. The `bounding_box` implementation takes component minima and maxima over the three vertices.

## Materials

`/src/material.rs` `Material` declares `scatter` with an incoming ray, a hit record, and a mutable generator reference. The return value is an optional pair of attenuation color and scattered ray. `None` means absorption.

`/src/material.rs` `Lambertian` stores an `albedo` color. The scatter direction is the hit normal plus a random unit vector from `/src/material.rs` `random_unit_vector`, and the attenuation is the albedo.

`/src/material.rs` `Metal` stores an `albedo` color and a `fuzz` factor. The scatter direction is the reflection of the unit incoming direction about the normal, plus a random unit vector scaled by the fuzz factor. A direction with a dot product of zero or less against the normal returns `None`.

`/src/material.rs` `Dielectric` stores a `refraction_index`. The scatter computes the ratio from the front face flag, applies total internal reflection when the ratio times the sine of the incident angle exceeds 1, applies reflection when the Schlick value from `/src/material.rs` `schlick` exceeds a random value, and refracts otherwise through `/src/material.rs` `refract`. The attenuation is white. The helper `/src/material.rs` `reflect` computes the reflection vector.

## Randomness and PNG writing

`/src/rng.rs` `Rng::new` stores the seed with a minimum of 1 through `seed.max(1)`. `/src/rng.rs` `Rng::next_u64` applies the xorshift64 star steps with shifts 12, 25, and 27 and a multiplication by 0x2545F4914F6CDD1D with wrapping. `/src/rng.rs` `Rng::next_f64` maps the high bits of the next value into the range 0 to 1. The render uses seed 7 from `/src/main.rs`.

`/src/png.rs` `write_png` builds scanlines with a zero filter byte per row and the shared byte conversion from `/src/main.rs` `to_byte`. The writer emits the PNG signature, an IHDR chunk with bit depth 8 and color type 2, one IDAT chunk, and an empty IEND chunk through `/src/png.rs` `write_chunk`. The IDAT data starts with the zlib header bytes 0x78 and 0x01, then stored deflate blocks of at most 65535 bytes with a final block flag byte, a little endian length, the complement of the length, and the block bytes. The Adler-32 checksum from `/src/png.rs` `adler32` ends the zlib data. The CRC-32 checksum from `/src/png.rs` `crc32` covers each chunk type and data.

## Change procedures

### Add an object to the scene

1. Construct the object with a material in `/src/main.rs` `scene`.
2. Add the boxed object to the hittable list in `/src/main.rs` `scene`.
3. Run the test suite and render a small image to inspect the result.

### Add a material

1. Define the material struct in `/src/material.rs` with the fields the scatter rule needs.
2. Implement `/src/material.rs` `Material` for the struct and return `None` for absorption.
3. Add unit tests in `/src/material.rs` for attenuation, the scattered origin, and the absorption case.
4. Attach the material to an object in `/src/main.rs` `scene` or in a test.

### Add a shape

1. Create a module file for the shape under `/src/`.
2. Declare the module in `/src/main.rs`.
3. Implement `/src/hittable.rs` `Hittable` with `hit` and `bounding_box`, returning `None` from `bounding_box` for an unbounded shape.
4. Record texture coordinates in the hit record.
5. Add unit tests for a hit, a miss, and the bounding box.

### Add an output format

1. Add a variant to the format enum in `/src/main.rs`.
2. Accept the format value in `/src/main.rs` `parse_args` and `/src/main.rs` `resolve_format`.
3. Write an encoding function with the signature of `/src/main.rs` `write_ppm` or `/src/png.rs` `write_png`.
4. Dispatch to the encoding function in `/src/main.rs` `run` and extend `/tests/cli.rs` with a format selection case.

## Tests

Each module carries inline unit tests in a test submodule. `/src/vec3.rs` and `/src/ray.rs` carry no inline tests. `/src/camera.rs` carries no inline tests.

| File | Coverage |
| --- | --- |
| `/src/main.rs` | Top row sky color, multi sample reproducibility, and sample count effect on a pixel |
| `/src/hittable.rs` | Scene list bounding box skip, plane test without a box, and nearest hit order |
| `/src/material.rs` | Diffuse albedo and direction, metal reflection and absorption, glass refraction, total internal reflection, and head on transmission |
| `/src/sphere.rs` | Near hit, back face hit, texture coordinates, and a miss beside the sphere |
| `/src/plane.rs` | Plane hit with modulo texture coordinates |
| `/src/triangle.rs` | Barycentric hit coordinates and a miss past the hypotenuse |
| `/src/aabb.rs` | Box hit and miss, a flat box, and bounding boxes for a sphere, a triangle, and a plane |
| `/src/rng.rs` | Same seed sequence equality |

`/tests/cli.rs` runs the binary as a subprocess. One test decodes a PNG, checks the signature, chunk CRC-32 values, the single IDAT chunk, the stored block lengths and complements, and the Adler-32 trailer, and compares PNG pixels with PPM pixels at matching settings. One test rejects an unknown option, an unparsable width, and zero samples with the exit status and no output file. One test selects the format from the output extension, lets an explicit format win, and rejects an output path with an unsupported extension and no explicit format.

Run the build and the quality gates with the following commands.

```bash
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```
