# Report A: command-line/reject-a-bad-option

## Steps and results

- Step: Build the project (`cargo build`)
  Result: pass
  Actual: Exit code 0; `Finished dev profile`.

- Step: Run the program with an unknown option, `cargo run --release -- --bogus`
  Result: pass
  Actual: Exit code 2. It printed no image/render progress and wrote to stderr:
  `error: unexpected argument --bogus` followed by
  `usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]`.
  The program refused, explained the problem and stopped with a failure status.

- Step: Check that the failed run left no image at `/tmp/opencode/user-test.png` (`file /tmp/opencode/user-test.png`)
  Result: pass
  Actual: `cannot open ... (No such file or directory)`. The bogus run produced no image, and the failure happened before any render output.

- Step: Sanity-check a valid render still works, `cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/user-test.png`
  Result: pass
  Actual: Exit code 0, progress to 100%; `file` reports `PNG image data, 80 x 40, 8-bit/color RGB, non-interlaced`.

- Step: Check another value the program does not understand, `--format jpeg`
  Result: pass
  Actual: Exit code 2; stderr `error: --format must be png or ppm, got jpeg` plus the usage line.

- Step: Check an out-of-range value, `--samples 0`
  Result: pass
  Actual: Exit code 2; stderr `error: --samples must be at least 1, got 0` plus the usage line.

- Step: Run the test suite (`cargo test`)
  Result: pass
  Actual: 9 tests passed, including `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit`.

## Improvements

- None observed for this story. The refusal message names the offending argument and repeats the full usage, which is clear and actionable.

## What works well

- An unknown option is rejected with a specific message and a non-zero exit code (2), not a silent render.
- The message goes to stderr while stdout stays clean.
- Bad values for known options (`--format jpeg`, `--samples 0`) are rejected the same way, with the offending value and the accepted values named.
- The program continues to render valid requests correctly.

## Ambiguity

- The story asks to confirm "without writing an image", but the allowed command list only lets me inspect `/tmp/opencode/user-test.png`, not the program's default output path that the `--bogus` run would otherwise use. The bogus run failed at argument parsing with no render progress before exiting, so no image was produced.
