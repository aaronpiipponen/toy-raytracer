# Report A: output/save-a-png-image

## Steps and results
- Step: Build the project (`cargo build`)
  Result: pass
  Actual: Exit 0, "Finished `dev` profile" with no warnings or errors.
- Step: Render a PNG at a chosen size, `--width 80 --height 40 --samples 4 --output /tmp/opencode/user-test.png`
  Result: pass
  Actual: Exit 0. Program wrote the file; cargo's own `Finished`/`Running` lines and a percentage progress bar went to stderr only. Standard output was empty.
- Step: Confirm the output is a real PNG (`file /tmp/opencode/user-test.png`)
  Result: pass
  Actual: `PNG image data, 80 x 40, 8-bit/color RGB, non-interlaced` — a genuine PNG at the requested path and size.
- Step: Render with an explicit PPM format and check the header (`--format ppm ... --output /tmp/opencode/user-test.ppm`, then `sed -n '1,2p'`)
  Result: pass
  Actual: Exit 0; first two lines `P3` then `80 40`, a valid PPM header for the requested 80x40 image.
- Step: Render with defaults `--output /tmp/opencode/user-test-defaults.png` and inspect (`file ...`)
  Result: pass
  Actual: Exit 0; `PNG image data, 400 x 200, 8-bit/color RGB, non-interlaced`. The output path is honoured and the format follows the `.png` extension.
- Step: Reject an unknown option (`--bogus`)
  Result: pass
  Actual: Exit 2 with `error: unexpected argument --bogus` and a usage line naming `--format png|ppm`, on stderr; stdout empty.
- Step: Reject an unsupported format (`--format jpeg`)
  Result: pass
  Actual: Exit 2 with `error: --format must be png or ppm, got jpeg` and the usage line; stdout empty.
- Step: Reject a zero sample count (`--samples 0`)
  Result: pass
  Actual: Exit 2 with `error: --samples must be at least 1, got 0` and the usage line; stdout empty.
- Step: Run the test suite (`cargo test`)
  Result: pass
  Actual: Exit 0; 5 unit tests and 4 CLI integration tests pass, including `writes_a_png_whose_pixels_match_the_ppm_render`, `reports_row_progress_on_standard_error_and_keeps_standard_output_clean`, and the format-selection tests.

## Bugs
- None found.

## Improvements
- The percentage progress output is written to stderr with no newline and no carriage return between updates, so it renders as one long `2%5%7%...` wall of text rather than a single updating line. A `\r`-based redraw (or a final newline) would make it readable in a terminal and in logs.

## What works well
- A real PNG is produced at the requested path and size, and stdout stays completely empty; all diagnostics and progress go to stderr.
- The format is taken from the output extension and an explicit `--format` overrides it, both confirmed by integration tests.
- PPM output is a valid `P3` file at the requested dimensions, and the test suite proves the PNG pixels match the PPM render.
- Invalid options, unsupported formats and a zero sample count all fail loudly with clear messages and exit code 2, leaving stdout empty.
