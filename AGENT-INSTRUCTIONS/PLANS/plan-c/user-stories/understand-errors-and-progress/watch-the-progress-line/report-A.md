# Report A: understand-errors-and-progress/watch-the-progress-line

## Steps and results
- Step: Run the default render (`cargo run --release`).
  Result: pass
  Actual: Standard output was empty. Standard error carried a progress indicator that climbed `0%` … `100%`, rendered as one continuously updated line (the percentages are concatenated with no newline between them).
- Step: Run a small render (`--width 80 --height 40 --samples 1 --output /tmp/opencode/small.png`).
  Result: pass
  Actual: stdout empty; stderr showed `2% 5% 7% … 100%`, one update per row (40 rows, ~2.5% per row).
- Step: Run an odd-size render (`--width 123 --height 45 --samples 1 --output /tmp/opencode/odd-size.png`).
  Result: pass
  Actual: stdout empty; stderr showed `2% 4% 6% … 100%`, one update per row (45 rows, ~2.2% per row).
- Step: Run a tiny render (`--width 8 --height 4 --samples 1 --output /tmp/opencode/tiny.ppm`).
  Result: pass
  Actual: stdout empty; stderr showed `25% 50% 75% 100%`, one update per row (4 rows).
- Step: Run a heavier render (`--width 120 --height 60 --samples 16 --output /tmp/opencode/samples-16.png`).
  Result: pass
  Actual: stdout empty; stderr showed `1% 3% 5% … 100%`, one update per row (60 rows), climbing steadily to completion.
- Step: Run the progress render command (`--width 80 --height 40 --samples 1 --output /tmp/opencode/progress.png`).
  Result: pass
  Actual: stdout empty; stderr showed `2% 5% … 97% 100%`, one updated line.

## Improvements
- The progress line does not appear to emit a trailing newline after `100%`; the next shell output (or prompt) would land on the same line. A final newline after completion would leave the terminal tidy.
- Progress starts at the first row's percentage (e.g. `2%` for 40 rows) rather than `0%`; the default render did show `0%`. A consistent starting point (always `0%` before any row) would be more uniform.

## What works well
- Progress goes to standard error only; standard output stayed completely empty in every render.
- The indicator updates a single line rather than printing a new line per row.
- Progress climbs monotonically to `100%` and reaches completion on every size tested, including odd sizes (123x45) and tiny sizes (8x4).
- Granularity matches one update per row across all tested dimensions.
