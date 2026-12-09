# Code architecture

This page maps the raytracer's modules and data structures and names the tests that cover each part.

## Entry point and data flow

`main` in `src/main.rs` reads the arguments and calls `parse_args`, which returns a `Settings` value. `run` reads the width, height and sample count from the settings and passes them to `render`. `render` builds the fixed scene with `scene`, creates a `Camera` from the width and height, and seeds one `Rng`.

For each pixel, `render` casts the number of sample rays through `Camera::ray` and calls `ray_colour` for each one. `ray_colour` asks `HittableList::hit` for the nearest object and `Material::scatter` for the next ray, up to the bounce limit. It returns the accumulated color or black.

`render` averages the samples, stores each color, and reports the finished rows. It returns a `Vec<Colour>` in row order from the top of the image. `run` passes the pixels to `png::write_png` or `write_ppm`, collects the bytes, and writes the file with `fs::write`.

## Modules

The crate root declares each module in `src/main.rs`.

| Path | Main symbols | Responsibility |
| --- | --- | --- |
| `src/main.rs` | `main`, `parse_args`, `run`, `render`, `ray_colour`, `sky_colour`, `scene`, `to_byte`, `write_ppm` | Command line, render loop, fixed scene, output selection |
| `src/camera.rs` | `Camera` | Pinhole viewport and ray generation |
| `src/ray.rs` | `Ray` | Origin, direction and the point along the ray |
| `src/hittable.rs` | `HitRecord`, `Hittable`, `HittableList` | Hit data, the object trait, and the nearest-hit list |
| `src/aabb.rs` | `Aabb` | Ray test against an axis-aligned box |
| `src/material.rs` | `Material`, `Lambertian`, `Metal`, `Dielectric` | Scatter models and the reflection, refraction and reflectance helpers |
| `src/sphere.rs` | `Sphere` | Sphere intersection, texture coordinates and bounds |
| `src/plane.rs` | `Plane` | Infinite plane intersection and texture coordinates |
| `src/triangle.rs` | `Triangle` | Triangle intersection and bounds |
| `src/vec3.rs` | `Vec3`, `Colour` | Vector arithmetic and the color alias |
| `src/rng.rs` | `Rng` | Seeded xorshift64* generator |
| `src/png.rs` | `write_png`, `crc32`, `adler32` | PNG chunk writer and checksums |

## Data structures

`HittableList` holds `Vec<Box<dyn Hittable>>` in its `objects` field. Every shape implements `Hittable`, with `hit` returning an optional `HitRecord` and `bounding_box` returning an optional `Aabb`.

`HitRecord` holds the distance `t`, the hit `point`, the `normal`, the material as `Rc<dyn Material>`, the `front_face` flag, and the texture coordinates `u` and `v`. Its constructor sets the normal to face against the ray.

Each shape stores its material as `Rc<dyn Material>`. A hit clones that pointer into the record, so the object and its records share one material value. The scene creates a separate `Rc` for each object.

`Camera` stores the origin, the lower-left viewport corner, and the horizontal and vertical viewport edges. `Camera::new` derives the viewport from the aspect ratio, and `Camera::ray` maps a point in the unit square to a ray.

`Settings` holds the width, height, sample count, output path and `Format`. `Aabb` holds `min` and `max` points. `Rng` holds one `u64` state and returns values in the range 0 to 1.

## Where to change behavior

| Change | Location |
| --- | --- |
| Scene contents | `scene` in `src/main.rs` |
| Default sample count, 16 | `DEFAULT_SAMPLES` in `src/main.rs` |
| Bounce limit, 50 | `MAX_BOUNCES` in `src/main.rs` |
| Random seed, 7 | `SEED` in `src/main.rs` |
| Default size and output path | `DEFAULT_WIDTH`, `DEFAULT_HEIGHT` and `DEFAULT_OUTPUT` in `src/main.rs` |
| A shape type | Implement `Hittable` with `hit` and `bounding_box`, declare the module in `src/main.rs`, and add the object in `scene` |
| A material type | Implement `Material::scatter` in `src/material.rs` |
| Command-line options | `parse_args`, `next_value`, `parse_dimension`, `parse_format`, `resolve_format` and `USAGE` in `src/main.rs` |
| An output format | `Format` and `run` in `src/main.rs`, with `png::write_png` or `write_ppm` |
| The progress line | The `write!` call in `render` |
| Channel conversion | `to_byte` in `src/main.rs` |

## Tests

Unit tests sit in `#[cfg(test)]` modules beside the code.

| Test module | Coverage |
| --- | --- |
| `src/aabb.rs` | The box test returns true for a crossing ray and false for a missing ray |
| `src/sphere.rs` | Near and back faces, texture coordinates, a miss, and the bounding box |
| `src/plane.rs` | A front hit with texture coordinates, a parallel miss, and the absent box |
| `src/triangle.rs` | A barycentric hit and the bounding box |
| `src/material.rs` | Diffuse attenuation and direction, metal with zero fuzz and full fuzz, glass total internal reflection, glass refraction, and glass reflection at a grazing angle |
| `src/rng.rs` | The same seed gives the same sequence |

The integration tests in `tests/cli.rs` run the built binary:

- `writes_a_png_whose_pixels_match_the_ppm_render` compares PNG and PPM pixels at three positions.
- `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit` checks a non-zero exit, standard error output, and no file for an unknown option, a non-numeric width, and zero samples.
- `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win` covers the extension choice, the explicit format override, and an unknown extension.

The PNG decoder in `tests/cli.rs` checks the signature, every chunk CRC, the IHDR fields, the single IDAT chunk, the stored-block lengths and complements, the Adler-32 trailer, and the filter byte of each row.

The render tests in `src/main.rs` check that the top row is sky, that the sample count changes the averaged pixels, and that the same seed renders the same pixels.
