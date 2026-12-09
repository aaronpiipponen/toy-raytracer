# Report B: render-the-fixed-scene/see-the-whole-image

## Steps and results

- Step: Build the program with `/home/opc/.cargo/bin/cargo build`.
  Result: pass
  Actual: exit code `0`; stderr `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.01s`; no errors.

- Step: Render with `/home/opc/.cargo/bin/cargo run --release`.
  Result: pass on the parts that could be observed
  Actual: exit code `0`. Cargo's messages went to stderr (`Finished \`release\` profile ...`, `Running \`target/release/toy-raytracer\``), and stdout began with `P3`, then `200 100`, then `255`, followed by pixel lines.
  Note: `tester_cli` truncated the returned stdout after the first portion of the image, so the total of 20,003 lines and the final complete pixel line could not be counted directly. Nothing observed contradicted the expectation; this is a limit of the test tool, not an observed product fault.

- Step: Check the sky in the first pixel line after the header.
  Result: pass
  Actual: first pixel line is `165 201 255`; blue (`255`) is greater than red (`165`).

- Step: Find the run of lines reading exactly `127 127 255` (the triangle).
  Result: not verified
  Actual: the returned stdout was cut off while still in the smooth sky region (colours around `147-167 190-202 255`); no `127 127 255` line appeared in the visible portion, and the truncation prevented reaching the triangle's rows. Indirect evidence only: `cargo test` passes `triangle::tests::a_ray_hits_the_triangle_inside_its_edges` and `hittable::tests::the_list_skips_an_object_whose_box_the_ray_misses`, so the triangle geometry and the box-skip path are individually exercised, but the rendered triangle region was not seen.

- Step: Check the centre sphere and ground sphere in the remaining lines.
  Result: not verified (partly supported)
  Actual: the visible top rows vary smoothly with no black or white band. `cargo test` passes `tests::the_top_row_is_sky` and `tests::the_center_pixel_shows_the_sphere_facing_the_camera`, which support the sky and centre sphere. The full image, the ground sphere and the completeness of every pixel line were not observable because of the stdout truncation.

## Bugs
No product bugs observed. The only blocked checks stem from the test harness truncating long stdout, not from the program: the build and render both exited `0`, emitted the correct header and kept cargo's messages out of stdout.

## Improvements
- `tester_cli` should let a test see long output: the 20,003-line PPM exceeds the returned-output limit, so the picture cannot be inspected past its first few rows. A way to page through stdout, save it to a readable file, or return a line count/checksum would let this story's triangle and completeness checks be verified directly.

## What works well
- The build is clean and fast, and `cargo run --release` exits `0`.
- The PPM header is exactly `P3`, `200 100`, `255`, and cargo's build messages stay on stderr while stdout holds only the picture.
- The top-left pixel is pale blue (`165 201 255`, blue > red), matching the promised sky.
- All 13 unit tests pass, including the top-row sky, the centre-sphere pixel, the triangle ray hit and the bounding-box skip behaviour.
