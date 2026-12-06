# Modules

The source split gives each type, shape, material and writer a module, and the scene and command line live in the binary root.

## Module map

The binary crate has one root module, `src/main.rs`, which declares every other module with `mod`. The modules depend on each other through those declarations and the Rust standard library.

| Module | Responsibility |
|---|---|
| `src/main.rs` | Declares the modules, parses the command line, builds the fixed scene, runs the render loop, computes the sky colour, converts channels to bytes, writes PPM and drives the process exit status |
| `src/vec3.rs` | Defines `Vec3` and the `Colour` alias, with vector arithmetic and the `dot`, `cross`, `length` and `unit` methods |
| `src/ray.rs` | Defines `Ray` with an origin, a direction and the `at` method for a point along the ray |
| `src/camera.rs` | Defines `Camera`, the pinhole camera that generates one ray per viewport point |
| `src/aabb.rs` | Defines `Aabb`, an axis-aligned box, and its ray-box test |
| `src/hittable.rs` | Defines `HitRecord`, the `Hittable` trait and `HittableList` |
| `src/sphere.rs` | Defines `Sphere` and its hit test, bounding box and texture coordinates |
| `src/plane.rs` | Defines `Plane`, the infinite plane, and its hit test and texture coordinates |
| `src/triangle.rs` | Defines `Triangle` and its Möller-Trumbore hit test, bounding box and barycentric texture coordinates |
| `src/material.rs` | Defines the `Material` trait, `Lambertian`, `Metal`, `Dielectric` and the shared vector helpers |
| `src/png.rs` | Writes an 8-bit RGB PNG with one `IDAT` chunk of stored deflate blocks |
| `src/rng.rs` | Defines `Rng`, the seeded xorshift64* generator |

## Key types

| Type | Module | Role |
|---|---|---|
| `Vec3` | `src/vec3.rs` | A three-component `f64` vector for points, directions and colours |
| `Colour` | `src/vec3.rs` | An alias of `Vec3` for red, green and blue in the range 0 to 1 |
| `Ray` | `src/ray.rs` | An origin and a direction, with `at(t)` returning `origin + direction * t` |
| `Camera` | `src/camera.rs` | The pinhole camera, built from an aspect ratio |
| `Aabb` | `src/aabb.rs` | Two opposite corners and a slab test over the three axes |
| `HitRecord` | `src/hittable.rs` | The distance, point, ray-facing normal, front-face flag, texture coordinates and material of one hit |
| `Hittable` | `src/hittable.rs` | The trait with `hit` and `bounding_box` |
| `HittableList` | `src/hittable.rs` | The scene, a vector of boxed `Hittable` objects with a nearest-hit walk |
| `Sphere` | `src/sphere.rs` | A center, a radius and a material |
| `Plane` | `src/plane.rs` | A point, a unit normal and a material |
| `Triangle` | `src/triangle.rs` | Three vertices and a material |
| `Material` | `src/material.rs` | The trait with `scatter`, returning an attenuation and a scattered ray or `None` |
| `Lambertian` | `src/material.rs` | A diffuse material with an albedo |
| `Metal` | `src/material.rs` | A reflective material with an albedo and a fuzz factor |
| `Dielectric` | `src/material.rs` | A refractive material with a refractive index |
| `Rng` | `src/rng.rs` | The seeded generator, with `next_u64` and `next_f64` |

The `Hittable` and `Material` traits use dynamic dispatch. A scene stores `Box<dyn Hittable>` values and each shape stores an `Rc<dyn Material>`, so one material value can be shared by several objects.

## Scene and render loop

`src/main.rs` holds the constants that shape a render. `DEFAULT_WIDTH` is 400, `DEFAULT_HEIGHT` is 200, `DEFAULT_SAMPLES` is 16, `DEFAULT_OUTPUT` is `render.png`, `SEED` is 7 and `MAX_BOUNCES` is 50.

The function `scene` builds a `HittableList` with five objects in this order.

| Object | Material | Position and size |
|---|---|---|
| Sphere | Lambertian, albedo `(0.7, 0.3, 0.3)` | Center `(0, 0, -1)`, radius 0.5 |
| Sphere | Lambertian, albedo `(0.8, 0.8, 0.8)` | Center `(0, -100.5, -1)`, radius 100 |
| Sphere | Metal, albedo `(0.8, 0.8, 0.8)`, fuzz 0.3 | Center `(0.85, -0.25, -1.3)`, radius 0.25 |
| Sphere | Dielectric, refractive index 1.5 | Center `(-0.85, -0.25, -1.3)`, radius 0.25 |
| Triangle | Lambertian, albedo `(0.2, 0.6, 0.3)` | Vertices `(-1.6, 0.2, -2)`, `(1.6, 0.2, -2)` and `(0, 1.6, -2)` |

The function `render` builds the scene and the camera, creates one `Rng` from `SEED`, and walks the rows from the top. For each pixel it draws `samples` jittered rays, averages their colours and appends the result to a flat row-major vector. After each row it writes the finished percentage to standard error.

The function `ray_colour` runs the bounce loop. It walks the scene list, calls `Material::scatter` on each hit, multiplies the attenuation and follows the scattered ray. A miss returns the attenuation times `sky_colour`, an absorbed ray returns black, and the 50-bounce limit returns black.

The function `run` renders the pixels, dispatches to `png::write_png` or `write_ppm` on an in-memory buffer, and writes the buffer to the output path. The function `main` parses the arguments, prints an error and exits with status 2 on a command-line error, and exits with status 1 on a render or write error.

## Where to change what

| Goal | Place |
|---|---|
| Add, move or remove a scene object | `scene` in `src/main.rs` |
| Change a material parameter | The constructor call in `scene`, or the fields in `src/material.rs` |
| Add a material | `src/material.rs`, then use it in `scene` |
| Change the camera | `Camera::new` and `Camera::ray` in `src/camera.rs` |
| Change the sample count or the pixel loop | `render` in `src/main.rs` |
| Change the bounce limit | `MAX_BOUNCES` in `src/main.rs` |
| Change the random seed | `SEED` in `src/main.rs` |
| Change the PNG layout | `write_png`, `write_chunk` and `write_stored_blocks` in `src/png.rs` |
| Change the PPM layout | `write_ppm` in `src/main.rs` |
| Add a command-line option | `parse_args`, `Settings` and `USAGE` in `src/main.rs` |
| Change format selection | `resolve_format` in `src/main.rs` |

`HittableList::add` accepts any `Box<dyn Hittable>`, so another shape implements the `Hittable` trait and joins the scene without a change to the scene list. A shape that encloses no finite volume returns `None` from `bounding_box` and is tested for every ray.

## Tests

Some source files hold a `#[cfg(test)]` test module, and the command-line tests sit in `tests/cli.rs`.

| Test file | Tests | What they pin |
|---|---|---|
| `src/aabb.rs` | `a_ray_through_the_box_hits_it`, `a_ray_beside_the_box_misses` | The box test accepts a crossing ray and rejects a parallel miss |
| `src/hittable.rs` | `the_list_skips_an_object_whose_box_the_ray_misses` | The scene list trusts the bounding-box test before the object test |
| `src/sphere.rs` | `a_ray_through_the_center_hits_the_near_surface`, `a_ray_from_inside_the_sphere_hits_the_back_face`, `the_near_surface_has_texture_coordinates_from_latitude_and_longitude`, `a_ray_beside_the_sphere_misses` | The distance, the face side, the flipped normal, the latitude and longitude coordinates and a miss |
| `src/plane.rs` | `a_ray_through_the_plane_hits_with_modulo_texture_coordinates` | The plane distance, the hit point, the face side, the normal and the modulo coordinates |
| `src/triangle.rs` | `a_ray_through_the_triangle_records_barycentric_coordinates`, `a_ray_inside_the_plane_but_outside_the_triangle_misses` | The barycentric coordinates, the normal and the edge rejection |
| `src/material.rs` | `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface`, `a_metal_with_no_fuzz_reflects_about_the_normal`, `a_metal_reflection_blurred_into_the_surface_is_absorbed`, `a_glass_ray_entering_at_an_angle_bends_toward_the_normal`, `a_glass_ray_inside_past_the_critical_angle_is_reflected` | The albedo, the diffuse direction, the mirror reflection, metal absorption, Snell's law and total internal reflection |
| `src/rng.rs` | `the_same_seed_gives_the_same_sequence` | Two generators with seed 7 produce the same values |
| `src/main.rs` | `the_top_row_is_sky`, `rendering_twice_with_the_same_seed_gives_the_same_pixels` | The sky at the top row and the pixel equality of two renders |
| `tests/cli.rs` | `writes_a_png_whose_pixels_match_the_ppm_render`, `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit`, `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win` | The PNG chunks and checksums, the selected pixels, the rejected input and the format precedence |

The command-line test decodes the PNG by hand. It checks the signature, every chunk CRC-32, the `IHDR` fields, the zlib header, the stored-block lengths, the Adler-32 and the scanline filter bytes. It then compares four pixels against a PPM render of the same options.

## Invariants

The crate declares no dependencies. `Cargo.toml` has an empty `[dependencies]` table, and every module uses the Rust standard library or another module of the crate.

All randomness comes from `src/rng.rs`. A render constructs one `Rng` from `SEED` and passes a mutable reference through the sample loop and the material scatter calls. No other module draws random values.

The render loop runs on one thread. The crate starts no threads and shares no state between threads.

The crate contains no `unsafe` block.
