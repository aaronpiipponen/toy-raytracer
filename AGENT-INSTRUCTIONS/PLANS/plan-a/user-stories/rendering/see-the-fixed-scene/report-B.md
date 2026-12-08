# Report B: rendering/see-the-fixed-scene

## Steps and results

- Step: Build the program — `cargo build`
  Result: fail (blocked, command not runnable)
  Actual: exit code 127, stdout empty, stderr `/bin/sh: cargo: command not found`. No build happened, so nothing about the build's exit code 0 or error text could be checked.

- Step: Render the fixed scene — `cargo run --release`
  Result: fail (blocked, command not runnable)
  Actual: exit code 127, stdout empty, stderr `/bin/sh: cargo: command not found`. No `P3` / `200 100` / `255` header, no pixel lines and no clean exit code 0 could be observed.

- Step: Check the image shape (header 200x100, max 255, every value 0..255)
  Result: fail (not reached)
  Actual: No image was produced because the render command could not start.

- Step: Check that the top of the image is sky (first pixel pale blue, blue 255, green ~227, red ~206; top rows pale blue from gamma 2 correction)
  Result: fail (not reached)
  Actual: No image was produced.

- Step: Check that the edges are averaged, not hard (blended boundary pixels between the red ball and the sky from 16 samples per pixel)
  Result: fail (not reached)
  Actual: No image was produced.

- Step: Check the layout of the scene (red ball roughly columns 72–129 / rows 22–80, centre near column 100 / row 50; sky/floor meeting near row 58; floor near bottom-left about (173, 197, 228); top and upper corners stay sky)
  Result: fail (not reached)
  Actual: No image was produced.

- Step: Check that the whole image was printed (no early stop, last rows hold floor colours to the bottom-right corner, command ends on its own with exit code 0)
  Result: fail (not reached)
  Actual: No image was produced; the command exited 127 immediately.

- Step: (extra check run) `cargo test`
  Result: fail (blocked, command not runnable)
  Actual: exit code 127, stderr `/bin/sh: cargo: command not found`.

## Bugs

### `cargo` is not on PATH, so no build or render can run

- Steps: Run `cargo build` (also `cargo run --release` and `cargo test`) through the test runner.
- Expected: `cargo build` exits 0 with no error text, and `cargo run --release` renders the PPM scene.
- Actual: Every command exits 127 with `/bin/sh: cargo: command not found` on stderr. The Rust toolchain is not reachable from the shell the test runner uses (likely `~/.cargo/bin` is absent from `PATH` for that non-interactive `/bin/sh`).

## Improvements

- Make the Rust toolchain reachable to the test runner: add the `cargo` binary directory to the non-interactive shell's `PATH` (for example in the runner environment or a profile that `/bin/sh -c` reads). Until then the whole CLI story suite is unrunnable, not just this story.
- Consider having `tester_cli` report a missing-tool condition distinctly, so a broken environment is not confused with a product failure when the story is scored.

## What works well

- The runner correctly uses the plan worktree and enforces the configured command list; all three listed commands were accepted and attempted (none were refused as outside the list).
