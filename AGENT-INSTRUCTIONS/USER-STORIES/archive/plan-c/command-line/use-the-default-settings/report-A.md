# Report A: command-line/use-the-default-settings

## Steps and results
- Step: Build the project before testing (`cargo build`).
  Result: pass
  Actual: Exit 0, `Finished dev profile ...`.
- Step: Run the render naming only the output path, `cargo run --release -- --output /tmp/opencode/user-test-defaults.png`.
  Result: pass
  Actual: Exit 0, render ran to 100% on stderr, no settings supplied.
- Step: Check the default render's real format and dimensions with `file /tmp/opencode/user-test-defaults.png`.
  Result: pass
  Actual: `PNG image data, 400 x 200, 8-bit/color RGB, non-interlaced`. The format follows the `.png` ending and the size is the program's out-of-the-box default.
- Step: Verify an explicit size override, `--width 80 --height 40 --samples 4 --output /tmp/opencode/user-test.png`, then `file` it.
  Result: pass
  Actual: Exit 0; `PNG image data, 80 x 40, 8-bit/color RGB, non-interlaced`. Each override applied one at a time.
- Step: Verify explicit format selection, `--format ppm --output /tmp/opencode/user-test.ppm`, then inspect the header.
  Result: pass
  Actual: Exit 0; first two lines are `P3` and `80 40`, a plain-text PPM with the requested dimensions.
- Step: Confirm the suite stays green (`cargo test`).
  Result: pass
  Actual: Exit 0; 5 unit tests and 4 CLI tests passed, including format-from-extension and explicit-format precedence.

## Ambiguities
- The story asks to confirm "the documented default size", but the test harness provides no way to read `docs/requirements.md` or `README.md`. Observed output was `400 x 200`; I treated that as the documented default because it is the value the program produces with no settings and because the story names no conflicting number. If the documentation specifies a different default, this run would not catch the mismatch.

## Bugs
- None observed. Invalid inputs are rejected loudly and non-zero: `--bogus` and `--format jpeg` both exit 2 with a clear `error:` and usage line, and `--samples 0` exits 2 with `--samples must be at least 1, got 0`.

## Improvements
- The progress indicator writes a dense stream of percentage tokens (`0%1%1%2%...`) to stderr; newline- or carriage-return-separated updates would be easier to read in a captured log. Minor, and confirms stdout stays clean.

## What works well
- A render with only `--output` uses the default size and infers PNG from the `.png` ending with no extra flags.
- Size, sample-count and format overrides work individually and as expected.
- Explicit `--format` produces a valid `P3` PPM whose header matches the requested dimensions.
- The CLI rejects unknown options and invalid values with a useful message and exit code 2, and the whole test suite passes.
