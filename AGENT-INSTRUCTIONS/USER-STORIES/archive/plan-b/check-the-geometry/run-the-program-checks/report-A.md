# Report A: check-the-geometry/run-the-program-checks

## Steps and results
- Step: Build the program with `~/.cargo/bin/cargo build`
  Result: pass
  Actual: Exit code 0, `Compiling toy-raytracer v0.1.0`, finished dev profile. No warnings.
- Step: Run the checks with `~/.cargo/bin/cargo test`
  Result: pass
  Actual: Exit code 0, `test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`. All named checks passed:
  - `a_ray_through_the_center_hits_the_near_surface` (sphere hit from outside)
  - `a_ray_from_inside_the_sphere_hits_the_back_face` (sphere hit from inside)
  - `the_near_surface_has_texture_coordinates_from_latitude_and_longitude` (sphere texture coordinates)
  - `a_ray_hits_the_plane_with_texture_coordinates` (plane texture coordinates)
  - `a_ray_hits_the_triangle_with_barycentric_coordinates` (triangle texture coordinates)
  - `a_ray_parallel_to_the_plane_misses` (ray misses a plane)
  - `aabb::a_ray_through_the_box_hits` (box the ray crosses)
  - `aabb::a_ray_beside_the_box_misses` (box the ray passes beside)
  - `the_list_skips_an_object_whose_box_the_ray_misses` (scene skips an object whose box is missed)
  - `the_center_pixel_shows_the_sphere_facing_the_camera` (centre of the picture)
  - `the_top_row_is_sky` (top row is sky)
  - Also present beyond the story list: `a_ray_beside_the_sphere_misses`, `the_same_seed_gives_the_same_sequence`.
- Step: Run the program with `~/.cargo/bin/cargo run --release`
  Result: pass
  Actual: Exit code 0. Emitted a P3 PPM stream, header `P3`, `200 100`, max value `255`, followed by pixel triples. The two picture unit tests above pass on the same build.

## Bugs
### Story names a ray-misses-a-triangle check that the suite does not contain
- Steps: Run `~/.cargo/bin/cargo test` and read the full test list.
- Expected: The story says the project ships "a ray that misses a triangle" check, in addition to the triangle texture-coordinate check.
- Actual: The suite has 13 tests and no triangle-miss test. The only triangle test is `a_ray_hits_the_triangle_with_barycentric_coordinates`, which covers a hit, not a miss. The miss case for triangles is therefore untested, even though the story's goal ("confirm every check passes") is otherwise met because no such check exists to fail.

## Improvements
- Add the missing ray-misses-a-triangle test so triangle miss behaviour is covered like the plane, sphere and box miss cases.
- The story's check list should match the shipped suite exactly; two tests (`a_ray_beside_the_sphere_misses`, `the_same_seed_gives_the_same_sequence`) exist that the story does not mention.

## What works well
- The build is clean: no compiler warnings and a fast compile.
- All 13 tests pass, including the sphere inside/outside hits, the face-side and normal-back-against-the-ray behaviour they exercise, and the texture coordinates for sphere, plane and triangle.
- The bounding-box path is covered by both a hit and a miss test, and the scene-list skip is confirmed to avoid testing a boxed object the ray misses.
- The two picture checks confirm the centre pixel shows the sphere and the top row is sky, and the release run renders the expected 200x100 PPM.
