# Report B: render-the-scene/render-the-fixed-scene

## Steps and results
- Step: Run `~/.cargo/bin/cargo run --release`.
  Result: pass
  Actual: Exit code 0. Build messages went to stderr (`Finished \`release\` profile ...`, `Running \`target/release/toy-raytracer\``) and the image data followed on stdout.

- Step: Find where the image data starts.
  Result: pass
  Actual: stdout begins `P3`, then `200 100`, then `255`.

- Step: Inspect the pixel lines after the header.
  Result: pass (for the lines returned)
  Actual: Every visible pixel line holds exactly three whole numbers in 0–255 (e.g. `165 201 255`). No blank lines or stray text among the visible pixel lines. **The tool cut the output short** after roughly the first two-to-three rows of pixels, so the check covers only that visible portion.

- Step: Inspect the first pixel line (top-left).
  Result: pass
  Actual: First pixel line is `165 201 255`; the third value (255) is larger than the first (165).

- Step: Find the triangle near rows ~20–50, columns ~130–155, expecting `127 91 250` forming an upright triangle.
  Result: fail (not verifiable — output truncated)
  Actual: The output was truncated within roughly the first 2–3 pixel rows, far above the triangle's expected rows (~20 down to ~50). No `127 91 250` lines and no triangle block were visible in the returned output, so this step could not be judged.

- Step: Check how the command ended.
  Result: pass
  Actual: Exit code 0. No error message from the program; only the stderr build notices plus the image on stdout.

## Bugs
### Output truncation prevents verifying the triangle
- Steps: Run `~/.cargo/bin/cargo run --release` and inspect the output returned by the CLI tool.
- Expected: The full 200x100 pixel body, including the triangle block around rows ~20–50 / columns ~130–155.
- Actual: The returned output stops after roughly the first 2–3 pixel rows; the triangle region is never shown. This is a limitation of the test tool's output capture, not of the program (the program exited 0 and produced well-formed data up to the cut).
- Note: This is a tool/harness limitation, recorded so the unverified step is not mistaken for a product pass.

## Improvements
- Raise the CLI tool's output cap or add an option to capture the full image body, so the triangle (and the rest of the picture) can be verified directly.
- Alternatively the story could compare against a checksum or filtered lines (e.g. `grep '127 91 250'`) to check the triangle within a short output, but only the three configured commands are available here.

## What works well
- The command builds and runs cleanly and exits 0.
- The image header is exactly `P3`, `200 100`, `255`, declaring a 200x100 plain-text image with max value 255.
- Pixel lines are cleanly formatted as three integers in 0–255 with no blank lines or noise.
- The top-left pixel `165 201 255` correctly has blue (third channel) larger than red (first), consistent with blue sky at the top.
