# Report A: output/save-a-ppm-image

## Steps and results
- Step: Render a picture with the PPM format explicitly requested, at width 80, height 40, 4 samples, into `/tmp/opencode/user-test.ppm`.
  Command: `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --format ppm --output /tmp/opencode/user-test.ppm`
  Result: pass
  Actual: Exit code 0. Standard output was empty. Progress (`2% ... 100%`) went to standard error, along with Cargo's `Finished`/`Running` lines. The command accepted `--format ppm`.
- Step: Read the first two lines of the produced file to check its format and declared picture size.
  Command: `sed -n '1,2p' /tmp/opencode/user-test.ppm`
  Result: pass
  Actual: The file starts with `P3` on the first line and `80 40` on the second line, matching the requested width and height. P3 is plain-text PPM.

## Bugs
None found in the story's path.

## Improvements
- The progress percentage is written to standard error, not standard output, so the story's "nothing printed on standard output" requirement holds; however a CLI user capturing only stdout sees no indication of progress. This is acceptable, but documenting that progress goes to stderr would remove doubt.

## What works well
- `--format ppm` is accepted and selects the PPM output path.
- The PPM header declares the same dimensions that were requested (`80 40`), and the format tag `P3` identifies the plain-text variant the story describes.
- Nothing is written to standard output during a normal render, as promised.
- Related edge behavior is clean and loud: an unsupported `--format jpeg` exits 2 with `error: --format must be png or ppm, got jpeg`, `--samples 0` exits 2 with `error: --samples must be at least 1, got 0`, and `--bogus` exits 2 with `error: unexpected argument --bogus`; each prints a usage line on standard error.
