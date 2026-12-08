# Report B: render-an-image/set-the-size-and-output-path

## Steps and results
- Step 1: Ran `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 1 --output /tmp/opencode/small.png`
  Result: pass
  Actual: exit code 0. stderr showed the build line, the run line, and a progress sequence rising from `2%` through `100%`. stdout was empty.

- Step 2: Open `/tmp/opencode/small.png` in an image viewer and confirm path, 80x40 pixels, and the sphere-and-sky scene.
  Result: not verifiable (blocked by tooling)
  Actual: this user test has no `base_url`, so the visual browser refuses (`tester_browser_navigate` on `file:///tmp/opencode/small.png` returned "this user test has no base_url ... its stories run CLI checks"). The configured `tester_cli` list contains only `cargo run` render commands, none of which reports a file's existence, size or pixel dimensions. I therefore could not confirm the file exists at that exact path, its pixel dimensions, or its contents. Step 1 proves the render command accepted the `--output` path and completed without error.

- Step 3: Ran `~/.cargo/bin/cargo run --release -- --width 123 --height 45 --samples 1 --output /tmp/opencode/odd-size.png`
  Result: pass
  Actual: exit code 0. stderr showed the run line and progress rising to `100%`. stdout was empty.

- Step 4: Open `/tmp/opencode/odd-size.png` and confirm 123x45 pixels, width and height applied independently.
  Result: not verifiable (blocked by tooling)
  Actual: same limitation as step 2. No viewer and no file-inspection command is available, so the pixel dimensions could not be read. The command exited 0 with the odd, asymmetric dimensions accepted.

## Bugs
None observed.

## Improvements
- Add a configured CLI check that reports output-file properties (for example a `file`/`identify`-style command, or a small dimension probe) so size-and-output-path stories can be verified end to end from a CLI-only session. Without it, the central claim of this story (pixel dimensions and written bytes) cannot be tested by the tester.

## What works well
- Both renders exited 0 with standard output empty, matching the story's stdout expectation.
- Progress on stderr rose monotonically to 100% in both runs.
- Non-default and asymmetric dimensions (`80x40` and `123x45`) were both accepted without error, including an odd width (123), which is consistent with width and height being applied independently.

## Ambiguity
- The B story's steps 2 and 4 require opening the produced image in a viewer, but this run is configured CLI-only. I recorded them as not verifiable rather than pass or fail; a verdict on the actual pixel dimensions needs an inspection tool.
