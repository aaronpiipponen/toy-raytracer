# Report B: render-an-image/render-with-defaults

## Steps and results
- Step: Run `~/.cargo/bin/cargo run --release` and wait for it to finish.
  Result: pass
  Actual: Exit code 0. Standard output was empty (no image bytes, no text). Standard error carried cargo's build lines (`Finished ... in 0.01s`, `Running target/release/toy-raytracer`) followed by a progress percentage that rose monotonically from `0%` through `100%`. The observed output ended at `100%` with nothing printed after it. The tool result does not expose the raw trailing bytes, so a terminating newline could not be confirmed byte-for-byte; the percentage stream ended cleanly on `100%`.
- Step: Look in the project root for the file `render.png`.
  Result: fail (not verifiable)
  Actual: The tester toolset gives no file-inspection capability: `tester_cli` accepts only the story's fixed command list (no `ls`, `stat` or `file`), and this user test has no `base_url`, so the browser tools refuse ("this user test has no base_url ... its stories run CLI checks"). Existence and fresh mtime of `render.png` could therefore not be verified.
- Step: Open `render.png` in an image viewer.
  Result: fail (not verifiable)
  Actual: No image viewer or file reader is available. `tester_browser_navigate` to `file:///home/opc/projects/toy-raytracer-runs/run007/parallel/plan-c/render.png` was refused with "this user test has no base_url". Dimensions (400x200) and scene content (sphere, ground plane, blue sky gradient) could not be checked.

## Bugs
None observed in the product. The two unverified steps stem from the test harness, not the program.

## Improvements
- Give a CLI-only story a way to assert file facts: a whitelisted `stat`/`file`/dimension-check command, or allow reading an output image via the browser (an image viewer address on the configured site).
- Expose the raw bytes of the stderr stream (or a repr) so the "ends on a new line" criterion can be judged precisely.
- When no `base_url` is configured, the report template's verification of produced files should say up front which steps are out of the harness's reach.

## What works well
- Exit status is exactly 0 with no flags.
- Standard output stays completely empty, as promised.
- The progress indicator is present, monotonic, reaches 100%, and leaves no trailing text on that line.
