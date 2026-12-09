# Architecture

The program is one binary built from a small set of modules, each owning one rendering concept and tested beside its code.

## Module map

| Module | Responsibility |
|---|---|
| `src/main.rs` | Settings, the fixed scene, the render loop, image dispatch, the command line and the program entry |
| `src/vec3.rs` | `Vec3` with dot and cross products, length, unit and arithmetic, and the `Colour` alias |
| `src/ray.rs` | `Ray` with an origin, a direction and `at(t)` |
| `src/camera.rs` | The pinhole camera and its ray through a viewport point |
| `src/aabb.rs` | `Aabb` and its slab test against a ray |
| `src/hittable.rs` | `HitRecord`, the `Hittable` trait and the `HittableList` scene |
| `src/material.rs` | The `Material` trait and the diffuse, metal and glass materials |
| `src/sphere.rs` | Sphere hits, texture coordinates and bounding box |
| `src/plane.rs` | Infinite plane hits, texture coordinates and no bounding box |
| `src/triangle.rs` | Triangle hits, barycentric coordinates and bounding box |
| `src/png.rs` | The PNG writer, its chunks and its checksums |
| `src/rng.rs` | The seeded xorshift64* random generator |

## Core types

`Vec3` holds three `f64` values for points, directions and colors. `Colour` is an alias for `Vec3` with channels in `0..=1`.

`Ray` holds an origin and a direction. Its `at(t)` method returns the point at distance `t`.

`HitRecord` holds the distance `t`, the point, the normal, the face side, the texture coordinates `u` and `v`, and the hit object's material. The normal always points against the incoming ray, and `front_face` records whether the ray hit the outward side.

`Hittable` has two methods. `hit` returns the nearest hit in a distance range, or nothing. `bounding_box` returns an `Aabb`, or nothing when the object has no finite box.

`HittableList` holds `Box<dyn Hittable>` objects. It returns the nearest hit across the list. When an object has a bounding box, the list tests that box first and skips the object on a miss. The list itself has no bounding box.

`Material` has one method. `scatter` returns an attenuation and a scattered ray, or nothing when the ray is absorbed. Materials are shared as `Rc<dyn Material>`.

## Scene and render flow

`main` collects the arguments and calls `parse_args`. A parse failure prints the error and usage lines and exits with status 2. On success, `run` calls `render`.

`render` builds the scene with `scene()`, builds the camera with the image aspect ratio, and creates one `Rng` with the fixed seed. It visits every row from the top and every column, takes the configured number of jittered samples, averages them, and reports each finished row to standard error.

Each sample calls `Camera::ray` and passes the ray to `ray_colour`. That function asks the scene for the nearest hit, calls the material's `scatter`, multiplies the accumulated color by the attenuation and continues with the scattered ray. A miss returns the sky gradient. An absorbed ray or a path at the 50-bounce limit returns black.

`run` turns the pixels into bytes with `png::write_png` or `write_ppm` and writes one file with `fs::write`. The two writers share `to_byte`, which applies the gamma 2 correction and scales a channel to 0 to 255.

The `plane` module is compiled, and the fixed scene holds no plane, so `main.rs` marks the module with `#[allow(dead_code)]`.

## Where to change behavior

| Behavior | Location |
|---|---|
| Default size, sample count, output name, seed and bounce limit | Constants in `src/main.rs` |
| The fixed scene | `scene()` in `src/main.rs` |
| Command-line options and their validation | `parse_args`, `parse_at_least` and `resolve_format` in `src/main.rs` |
| Pixel loop and sample jitter | `render` in `src/main.rs` |
| Ray path and sky gradient | `ray_colour` and `sky_colour` in `src/main.rs` |
| Camera position, viewport height and ray construction | `src/camera.rs` |
| Diffuse, metal and glass scattering rules | The `Material` implementations in `src/material.rs` |
| Shape hit tests and texture coordinates | `impl Hittable` in `src/sphere.rs`, `src/plane.rs` and `src/triangle.rs` |
| Bounding boxes | `bounding_box` in each shape module |
| PNG structure and checksums | `src/png.rs` |
| PPM output | `write_ppm` in `src/main.rs` |
| Random sequence | `src/rng.rs` |

## Tests

Unit tests live in a `#[cfg(test)]` module in each source file. Integration tests live in `tests/cli.rs` and run the built binary.

| Area | Tests |
|---|---|
| Bounding boxes | `a_ray_hits_the_box`, `a_ray_beside_the_box_misses`, `a_ray_hits_a_flat_box` |
| Materials | `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`, `a_metal_with_no_fuzz_reflects_about_the_normal`, `glass_refracts_an_entering_ray_toward_the_normal`, `glass_reflects_a_leaving_ray_past_the_critical_angle`, `glass_reflects_a_grazing_entering_ray_by_schlick`, `a_fuzzy_metal_reflection_into_the_surface_is_absorbed` |
| Sphere | `a_ray_through_the_center_hits_the_near_surface`, `a_ray_from_inside_the_sphere_hits_the_back_face`, `the_near_surface_has_texture_coordinates_from_latitude_and_longitude`, `a_ray_beside_the_sphere_misses` |
| Plane | `a_ray_hits_the_plane_with_texture_coordinates` |
| Triangle | `a_ray_hits_the_triangle_with_barycentric_coordinates` |
| Random generator | `the_same_seed_gives_the_same_sequence` |
| Render loop | `the_same_options_render_the_same_pixels`, `more_samples_change_the_pixels`, `the_center_pixel_shows_the_red_sphere`, `the_top_row_is_sky`, `the_triangle_is_rendered_above_the_sphere` |
| Command line | `writes_a_png_whose_pixels_match_the_ppm_render`, `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit`, `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win` |

The command-line tests decode the PNG output, check its chunks and checksums, read the PPM text and compare pixels. Run every test with `cargo test`.
