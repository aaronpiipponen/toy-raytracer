# Report A: choose-the-output-format/write-a-ppm

## Steps and results
- Step: Act as a user rendering a small image to a `.ppm` path:
  `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/tiny.ppm`
  Result: pass
  Actual: Exit code 0. Standard output was empty. The build/run line and the progress
  indicator (`25%50%75%100%`) went to standard error, so stdout stayed clean. The
  command ran twice with the same result.
- Step: Confirm the written output is a real PPM image with the requested 8x4 dimensions.
  Result: fail (not verifiable in this session)
  Actual: This session has no tool that can read or open the produced file. Only the
  `cargo run` commands from the configured CLI list are available, and none of them
  prints the file's magic number or header, so I could not confirm the `P6` signature,
  the `8 4` dimensions or the pixel payload.

## Bugs
No bugs observed.

## Improvements
- Add a way for the user test to inspect an output file's header and size (for example a
  configured `file`/`head`/`xxd` command, or a base URL serving `/tmp/opencode`), so a
  story about the written image can verify the format and dimensions instead of relying
  on exit code alone.

## What works well
- Naming the output with a `.ppm` extension is accepted and the run succeeds with exit
  code 0.
- The progress indicator and cargo messages stay on standard error; standard output is
  clean, as the story asks.
