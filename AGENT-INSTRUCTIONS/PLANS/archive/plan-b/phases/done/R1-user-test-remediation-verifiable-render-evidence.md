## Phase R1 - User-test remediation: verifiable render evidence (done)

**Status:** done.
**Gate level:** standard.

**Frozen contract:**
- `src/main.rs` tests module holds `the_triangle_pixel_hits_the_triangle_in_the_scene`. It casts the
  camera ray for column 40, output row 50 through `scene()` and asserts the hit point lies on the
  `z = -1` plane, that the recorded normal is `(0, 0, 1)`, and that the normal points against the
  ray. The triangle wins over the two spheres at that pixel, so the bounding-box dispatch passes the
  triangle through. The test asserts no colour, material, `u` or `v`.
- `src/main.rs` tests module holds `the_written_image_has_a_complete_header_and_pixel_lines`. It
  renders `WIDTH` by `HEIGHT`, writes the pixels through `write_ppm` into a buffer, and asserts the
  header lines `P3`, `200 100` and `255`, exactly `3 + WIDTH * HEIGHT` lines, and three channels per
  pixel line, each parsed as a whole number in `0..=255`. It asserts no pixel value.
- Production code is unchanged: `render`, `ray_colour`, `to_byte`, `scene`, `main`, `WIDTH`,
  `HEIGHT`, `write_ppm` and `Camera` keep their behavior, and the rendered 200 by 100 PPM is
  byte-identical to the base revision under `cmp`.
- `user-stories/render-the-fixed-scene/see-the-whole-image/A.md` states the goal as confirming the
  header and the visible start of the picture from the run, and the triangle and the complete image
  from the checks. It names no file, function, test or plan.
- `user-stories/render-the-fixed-scene/see-the-whole-image/B.md` uses only `cargo build`,
  `cargo test` and `cargo run --release`. Step 2 describes the two checks in behavior words. Step 3
  checks the header and the top-left sky pixel from the run and states that the tester tool shows
  `[output truncated]` after roughly the first 1,100 pixel lines. Step 4 names the pinned
  expectations as the reference. The story names no test function and asks for no before/after
  comparison or whole-stream inspection.
- Two test functions were added and none was deleted or changed, for four in the module.
- No dependency, `unsafe`, command line, file-output option, PNG, progress output or format change
  was added, and `docs/` is unchanged.

**Guarantees later work relies on:**
- The render story is checkable with three commands and needs no reference image or checksum.
- The triangle check depends on the fixed scene's triangle pixel and on the scene list's
  box-before-hit dispatch. A later change to either must keep that pixel's hit on the triangle.
- The tests assert geometry and output shape only, so the release merge may change rendered colours
  without invalidating them.
- The `UT` row is `done`: the approved report's approved non-interactive problems are remediated and
  the user test is not rerun.
