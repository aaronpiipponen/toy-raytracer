# Report A: progress/watch-the-progress-line

## Steps and results
- Step: Build the project (`cargo build`) and run the test suite (`cargo test`)
  Result: pass
  Actual: Build exited 0. Tests: 5 unit tests and 4 CLI tests all passed, including `reports_row_progress_on_standard_error_and_keeps_standard_output_clean`.
- Step: Start a small render (`cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/user-test.png`) and watch error output
  Result: pass
  Actual: Progress rose from `2%` through `5%`, `7%`, `10%`, … `97%`, `100%`. Forty updates were emitted for forty rows at roughly 2–3% per row, all on one growing line with no newline per row. Exit code 0.
- Step: Confirm standard output stays empty during and after that render
  Result: pass
  Actual: `stdout` was empty; all progress text appeared on `stderr`. The only other stderr lines were Cargo's own `Finished`/`Running` lines.
- Step: Confirm the finished picture is written only to its file (`file /tmp/opencode/user-test.png`)
  Result: pass
  Actual: `PNG image data, 80 x 40, 8-bit/color RGB, non-interlaced`.
- Step: Render the same image as PPM (`--format ppm --output /tmp/opencode/user-test.ppm`), checking stdout and the file header
  Result: pass
  Actual: `stdout` empty, progress on `stderr` rose to `100%`, exit code 0. `sed -n '1,2p'` shows `P3` then `80 40`.
- Step: Run the default render (`--output /tmp/opencode/user-test-defaults.png`)
  Result: pass
  Actual: Progress rose steadily and repeatedly to `100%` on one line, `stdout` empty, exit 0; `file` reports `PNG image data, 400 x 200`.
- Step: Misuse checks: `--bogus`, `--format jpeg`, `--samples 0`
  Result: pass
  Actual: Each exits 2 with a clear `error:` line plus a `usage:` line on `stderr` and an empty `stdout`; no progress line is printed for a rejected invocation.

## Improvements
- The progress percentage is coarse on short renders: with 40 rows the first update is already `2%` and values jump 2–3%, so there is never a `0%` starting point. A short render can be over before it visibly starts.
- On a 200-row default render each percentage is emitted twice (`0% 0% 1% 1% …`). The line is still one line, but the duplicate values carry no extra information.
- The progress line reports only a percentage; showing the current row out of the total (e.g. `row 12/40`) or a byte/pixel count would tell the user how much work remains more concretely than a rounded percentage.
- There is no distinct signal when rendering finishes and the file write begins. After `100%` the program goes quiet, so on the largest renders the user cannot tell whether the picture is being encoded or the process has stalled.

## What works well
- Progress updates replace each other on a single line instead of appending a new line per row, exactly as the story asks.
- Standard output stays completely empty for both PNG and PPM renders; only the file receives the picture and all progress goes to error output.
- The line reaches `100%` and the command exits 0 in every successful run.
- Defaults work without any options and produce a valid PNG.
- Invalid options, an unsupported format and a zero sample count are rejected with a non-zero exit, a specific error message and the usage line.
