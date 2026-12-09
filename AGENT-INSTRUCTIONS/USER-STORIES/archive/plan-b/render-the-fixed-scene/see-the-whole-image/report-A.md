# Report A: render-the-fixed-scene/see-the-whole-image

## Steps and results
- Step: Build the program with `/home/opc/.cargo/bin/cargo build`
  Result: pass
  Actual: Exit code 0, `Finished dev profile` in 0.01s.
- Step: Run the test suite with `/home/opc/.cargo/bin/cargo test`
  Result: pass
  Actual: Exit code 0, 13 passed, 0 failed. Includes `tests::the_top_row_is_sky`, `tests::the_center_pixel_shows_the_sphere_facing_the_camera`, and `hittable::tests::the_list_skips_an_object_whose_box_the_ray_misses`.
- Step: Run the program with `/home/opc/.cargo/bin/cargo run --release`
  Result: fail (not fully verifiable)
  Actual: Exit code 0, program renders to stdout. The header is correct: `P3`, `200 100`, max value `255`, followed by one RGB triple per pixel. Every value seen is in the 0-255 range. However `tester_cli` truncated the output after roughly 1,100 of the 20,000 pixel lines (the note `[output truncated]` appears mid-stream, twice, at the same point). That covers only the first few rows, which are sky. I could therefore not directly observe the triangle, the ground sphere, the small centre sphere (only inferred from the unit test), or count the full 20,000 pixels. No permitted command can redirect or filter the output.
- Step: Inspect the visible output rows for well-formedness and colour
  Result: pass
  Actual: Header well formed; visible rows are the blue sky gradient (values around 146-167 red, 190-202 green, blue 255), consistent with the described sky. Lines are one RGB triple each, no malformed or out-of-range token in the visible portion.

## Bugs
None observed.

## Improvements
- The real image cannot be inspected through the current test harness: the release run emits about 240 KB and `tester_cli` truncates it after a small fraction. A verifiable story needs either a way to write the PPM to a file, an option to render when output is redirected, or a smaller/`--check` mode. Today "the whole image, including the triangle" cannot be confirmed from the command output available to a tester.
- Add a scene-level assertion for the triangle (analogous to the existing top-row-sky and centre-sphere tests) so the presence of the triangle is covered by `cargo test` rather than only by reading a huge stdout stream.

## What works well
- The program builds cleanly and the full unit suite passes, including the bounding-box skip behaviour the story is worried about.
- The PPM header is correct and exactly matches the promised `P3`, 200x100, maxval 255 shape.
- The visible sky rows show a smooth, in-range colour gradient and one pixel per line, matching the described format.
- The centre-sphere and top-row-sky tests give confidence that the small sphere and sky are present, even though they were outside the truncated window of this run.

## Ambiguities
- The story asks to confirm the picture "looks the way it did before" the bounding-box skip was added, but no reference image or checksum is supplied and no command permits comparing outputs, so a before/after comparison is not possible here.
