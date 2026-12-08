# Report A: render-an-image/set-the-sample-count

## Steps and results
- Step: Render the same 120x60 scene at `--samples 1` (`/tmp/opencode/samples-1.png`)
  Result: pass
  Actual: Exit code 0; progress ran from 1% to 100%; no error output.
- Step: Render the same 120x60 scene at `--samples 16` (`/tmp/opencode/samples-16.png`)
  Result: pass
  Actual: Exit code 0; progress ran 1% to 100%; no error output.
- Step: Render the same 120x60 scene with no `--samples` flag, expecting the default of 16 (`/tmp/opencode/samples-default.png`)
  Result: pass (with limitation)
  Actual: Exit code 0; progress ran 1% to 100%. The CLI echoes only the flags that were passed (`--width 120 --height 60 --output ...`), never the effective sample count, and I have no tool to read or compare the resulting PNG files. I therefore confirmed that the default path renders a complete image, but could not independently confirm from the CLI that the default count is 16. The story states the default is 16 and there is no contradicting evidence.
- Step: Render the small scene at `--samples 1` (`--width 80 --height 40`, `/tmp/opencode/small.png`)
  Result: pass
  Actual: Exit code 0; progress ran to 100%.
- Step: Render an odd, non-square size at `--samples 1` (`--width 123 --height 45`, `/tmp/opencode/odd-size.png`)
  Result: pass
  Actual: Exit code 0; progress ran to 100%.
- Step: Render a small scene at `--samples 1` to confirm a finished image and progress reporting (`--width 80 --height 40`, `/tmp/opencode/progress.png`)
  Result: pass
  Actual: Exit code 0; progress advanced 2% to 100% with no gaps or errors.
- Step: Confirm an invalid sample count is rejected (`--samples 0`, `/tmp/opencode/reject-samples.png`)
  Result: pass
  Actual: Exit code 2; stderr: `error: samples must be at least 1: 0` followed by the full `usage:` line. No image produced.

## Bugs
None observed.

## Improvements
- Have the program print the effective settings (width, height, samples, format, output path) before rendering, so the default sample count can be confirmed from the CLI without inspecting the image file.
- Print a short render duration (or per-count timing) when it finishes, so a user can compare the cost of different sample counts as the story asks.
- Once random scattering exists, the sample-count difference will be visual; until then, note in the progress line that higher counts cost more time without changing the picture.

## What works well
- `--samples 1` and `--samples 16` are both accepted, and each render completes to 100% with exit code 0.
- The omitted `--samples` flag falls back to a default and still produces a complete render.
- Non-square/odd sizes and small sizes render cleanly at `--samples 1`.
- An out-of-range sample count is rejected clearly with a non-zero exit, a specific message, and usage text, and produces no file.
- Progress is reported consistently across sizes and counts.
