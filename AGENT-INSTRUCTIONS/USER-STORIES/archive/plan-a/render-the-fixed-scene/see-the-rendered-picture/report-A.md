# Report A: render-the-fixed-scene/see-the-rendered-picture

## Steps and results
- Step: Ran `/home/opc/.cargo/bin/cargo run --release` to render the fixed scene.
  Result: pass
  Actual: Exit code 0. stdout begins with the plain `P3` magic number, then `200 100` (width × height) and `255` (max colour), each on its own line. The pixel data that follows is one line per pixel with three whole numbers in 0–255. The tool truncates the very long stream partway through (ending on a bare `2` then `[output truncated]`), which the story says to expect.
- Step: Judged the top of the sky in the visible output.
  Result: pass
  Actual: The first pixels are pale blue with the blue channel pinned at 255, e.g. `206 227 255`, drifting toward more saturated blue toward the horizontal centre of the row, e.g. `194 221 255` / `193 220 255`, then back out to `206 227 255` at the right edge. This matches a sky that is blue overhead and pales toward the horizon, and it is consistent with a perspective camera (centre of the top row looks highest into the sky).
- Step: Ran `/home/opc/.cargo/bin/cargo run --release` a second time to explore.
  Result: pass
  Actual: Exit code 0 and byte-for-byte the same header and beginning of the pixel stream as the first run. The program renders a deterministic result with no options and no prompt for input.
- Step: Ran `/home/opc/.cargo/bin/cargo build`.
  Result: pass
  Actual: Exit code 0, "Finished `dev` profile [unoptimized + debuginfo]".
- Step: Ran `/home/opc/.cargo/bin/cargo test`.
  Result: pass
  Actual: Exit code 0, 12 passed; 0 failed. Includes `tests::the_top_row_is_sky`, `tests::the_same_options_render_identical_pixels` and `tests::the_sample_count_changes_the_pixels`.

## Improvements
- The header and the very first pixel rows are the only parts visible before truncation; a `-h`/`--help` flag or a short summary on stderr would make it easier for a newcomer to know the program finished and how big the picture is, though this is outside the "takes no options" contract of this story.

## What works well
- The `P3` header is exactly `P3`, `200 100`, `255` on three lines, matching the specified plain PPM format and the promised 200 × 100 size.
- The program exits with code 0 and the stream is deterministic across runs, so the output can be reproduced.
- The top of the sky is a plain, smooth pale-blue gradient that deepens toward the centre of the frame, exactly the "blue overhead, near-white at the horizon" behaviour the story describes.
- The 12 unit tests, including an explicit top-row-is-sky check and a determinism check, all pass alongside the render.

## Ambiguity
- Only the header and the top rows of the image are visible before the output is truncated; the surfaces (red, grey, metal and glass spheres) named in the story lie further down the stream and could not be checked here. The story states the material checks cover those, so this is not recorded as a failure.
