# Report B: progress/watch-the-progress-line

## Steps and results
- Step: `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/user-test.png`
  Result: pass
  Actual: exit code 0. Standard output empty. Standard error carried the build/release lines followed by the progress sequence `2% 5% 7% 10% ... 97% 100%`.

- Step: Read the standard-error output for a rising percentage.
  Result: pass
  Actual: the percentages rise monotonically from 2% through intermediate values (5%, 7%, ...., 95%, 97%) to 100%. In the captured stderr the values are joined on one visual line (`2%5%7%...100%`), i.e. separated by carriage returns rather than newlines, which matches the rewritten-single-line expectation.

- Step: Check the end of the standard-error output is terminated.
  Result: pass
  Actual: the captured stderr ends with `100%` followed by a newline; nothing is appended after the final percentage. The build "Finished"/"Running" lines precede the progress line and are unaffected.

- Step: `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --format ppm --output /tmp/opencode/user-test.ppm`
  Result: pass
  Actual: exit code 0. Standard output empty. Standard error shows the same rising percentage sequence `2% ... 100%` ending in a newline, identical to the PNG run. Progress is reported for the PPM format as well and never appears on standard output.

## Bugs
None observed.

## Improvements
- The first displayed value on this tiny 80x40x4 render is 2%, so the line never shows a 0% starting point; a `0%` initial write would make the very start of the line unambiguous, but this is cosmetic and consistent with "starts low".

## What works well
- Progress is emitted on standard error only; standard output stayed empty for both the PNG and PPM runs, so piping or redirecting stdout stays clean.
- The percentage series is monotonic, covers intermediate values evenly (roughly 2.5% steps), and reaches exactly `100%`.
- The final percentage is newline-terminated, so the terminal prompt is not left glued to the progress line.
- Identical behavior across the two output formats (PNG and PPM).

## Note
The captured text shows the percentages concatenated with no visible separator because carriage returns are non-printing; this is consistent with single-line rewriting and not with per-line output (which would have put each percentage on its own line). Verifying the raw `\r` bytes would require a hex dump, which was not among the permitted commands.
