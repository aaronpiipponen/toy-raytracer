# Architecture

The program is one binary of small modules that share one camera, one scene, one material interface and one image writer.

## Module map

| Module | Responsibility |
|---|---|
| `src/main.rs` | Scene, render loop, output selection and command line. |
| `src/png.rs` | PNG chunk and deflate writer. |
| `src/vec3.rs` | Vectors, colors and their arithmetic. |
| `src/ray.rs` | Ray origin, direction and point at a distance. |
| `src/camera.rs` | Pinhole camera and viewport rays. |
| `src/hittable.rs` | Hit record, `Hittable` trait and scene list. |
| `src/aabb.rs` | Axis-aligned bounding box and slab test. |
| `src/material.rs` | `Material` trait and the diffuse, metal and glass materials. |
| `src/plane.rs` | Infinite plane. |
| `src/triangle.rs` | Triangle. |
| `src/sphere.rs` | Sphere. |
| `src/rng.rs` | Seeded xorshift64* generator. |

The binary declares these modules in `src/main.rs`.

## Render flow

`main` parses the arguments into `Settings`, then `run` calls `render`. `render` builds the scene, a `Camera` and an `Rng`, then fills the pixels row by row from the top. `ray_colour` walks one path up to `MAX_BOUNCES` and returns the accumulated color. `run` writes the pixels with `png::write_png` or `write_ppm`, then writes the bytes to the output path. Progress goes to standard error inside `render`.

## Hit interface

`Hittable::hit(ray, t_min, t_max)` returns the nearest `HitRecord` with a distance in the open interval. `Hittable::bounding_box` returns `Some(Aabb)` for a sphere or triangle and `None` for a plane.

`HitRecord::new` computes `front_face` from the sign of the dot product between the ray direction and the outward normal. It stores a normal that faces against the ray, the distance, the point, the texture coordinates and the material.

`HittableList::hit` tests objects in insertion order, keeps the nearest hit, and lowers the distance limit to the nearest hit. It skips an object whose box the ray misses. An object without a box is always tested.

## Shapes

### Sphere

The sphere test solves the quadratic for the ray and the sphere. It takes the nearer root inside the distance interval, then the farther root, and reports no hit otherwise. The normal is the offset from the center divided by the radius. The texture coordinates are `u = phi / (2 pi)` and `v = theta / pi`, with `theta = acos(-normal.y)` and `phi = atan2(-normal.z, normal.x) + pi`.

### Triangle

The triangle test uses barycentric coordinates. It rejects a zero determinant, a barycentric coordinate outside 0 to 1, a coordinate sum above 1, and a distance outside the interval. The normal is the unit cross product of the two edges, and the barycentric coordinates are the texture coordinates.

### Plane

The plane test divides the offset to the plane by the dot product of the direction and the normal. It rejects a parallel ray and a distance outside the interval. It builds two in-plane axes from a helper axis, then takes the dot products of the offset modulo 1 as the texture coordinates.

### Bounding box

The slab test intersects the ray with each axis range and tracks the near and far distances. A ray parallel to an axis crosses only when its origin lies inside that slab. A flat box counts as a crossing, which the triangle box needs.

## Material interface

`Material::scatter` returns an optional attenuation and scattered ray. `None` means the ray is absorbed.

- The diffuse material adds a random unit vector to the normal and returns its albedo.
- The metal material reflects the unit direction and adds a random unit vector scaled by `fuzz`. It returns `None` when the scattered direction points into the surface.
- The glass material computes the eta ratio from the face side and the refractive index. It reflects on total internal reflection or when Schlick's approximation exceeds a random value, and it refracts otherwise. It returns a white attenuation.

`random_unit_vector` draws points in the unit ball by rejection sampling. `reflect`, `refract` and `schlick` hold the vector formulas.

## Output writer

`write_png` writes the signature, IHDR, one IDAT and IEND. Each chunk is a length, a type, the data and a CRC-32. The IDAT data starts with a zlib header and holds stored deflate blocks of at most 65535 bytes, with the last block marked final. The trailer is the Adler-32 of the raw scanlines.

`to_byte` clamps a channel, applies gamma 2 and scales it to 255.999. `write_ppm` writes the P3 header and one text line per pixel.

## Where to change behavior

- Scene: `scene()` in `src/main.rs`.
- Defaults and parsing: the constants and `parse_args` in `src/main.rs`.
- Format resolution: `resolve_format` in `src/main.rs`.
- Camera: `Camera::new` and `Camera::ray` in `src/camera.rs`.
- A material: `src/material.rs`.
- A shape: its own module.
- Bounding box: `Aabb` in `src/aabb.rs`.
- Random sequence: `Rng` in `src/rng.rs`.
- PNG encoding: `src/png.rs`.

## Tests

Unit tests sit beside the code they cover. The integration tests are in `tests/cli.rs`.

- `src/aabb.rs`: `a_ray_intersects_a_box_only_across_its_slabs`.
- `src/hittable.rs`: `the_list_skips_an_object_whose_box_the_ray_misses`.
- `src/material.rs`: `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`, `a_metal_with_no_fuzz_reflects_about_the_normal`, `a_metal_reflection_into_the_surface_is_absorbed`, `a_glass_ray_leaving_beyond_the_critical_angle_reflects`, `a_glass_ray_entering_refracts_toward_the_normal`.
- `src/plane.rs`: `a_ray_hits_the_plane_with_texture_coordinates_modulo_one`.
- `src/rng.rs`: `the_same_seed_gives_the_same_sequence`.
- `src/sphere.rs`: `a_ray_through_the_center_hits_the_near_surface`, `a_ray_from_inside_the_sphere_hits_the_back_face`, `the_near_surface_has_texture_coordinates_from_latitude_and_longitude`, `a_ray_beside_the_sphere_misses`.
- `src/triangle.rs`: `a_ray_hits_the_triangle_with_barycentric_coordinates`, `the_bounding_box_spans_the_three_vertices`.
- `src/main.rs`: `the_top_row_is_sky`, `the_same_options_render_the_same_pixels`, `more_samples_reduce_the_noise_between_neighbouring_pixels`, `the_scene_renders_the_triangle_in_the_upper_right`.
- `tests/cli.rs`: `writes_a_png_whose_pixels_match_the_ppm_render`, `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit`, `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win`, `reports_row_progress_on_standard_error_only`.

Run `cargo test` to run every test.
