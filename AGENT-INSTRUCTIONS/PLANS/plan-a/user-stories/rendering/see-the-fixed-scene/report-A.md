# Report A: rendering/see-the-fixed-scene

## Steps and results
- Step: `cargo build` (to confirm the project compiles before running it)
  Result: fail
  Actual: exit code 127, stderr `/bin/sh: cargo: command not found`
- Step: `cargo test` (to confirm the test suite passes)
  Result: fail
  Actual: exit code 127, stderr `/bin/sh: cargo: command not found`
- Step: `cargo run --release` (to print the PPM image on standard output and check the scene)
  Result: fail
  Actual: exit code 127, stderr `/bin/sh: cargo: command not found`. No image bytes were produced, so none of the story's goals (well-formed PPM, sky at the top, red ball in the middle, grey-blue floor at the bottom, gamma-corrected tones, soft edges) could be observed.

## Bugs
### Rust toolchain is not available to the CLI runner
- Steps: run any of the story's allowed commands, e.g. `cargo build`
- Expected: the command runs and returns exit code 0 (and `cargo run --release` prints a PPM image).
- Actual: every command exits 127 with `/bin/sh: cargo: command not found`. The runner environment does not expose `cargo` on PATH, so this test cannot exercise the product at all.

## Improvements
- Make the configured test runner use an environment where `cargo` is on PATH (for example, a login shell that sources the Rust environment, or an explicit toolchain path), so the allowed CLI commands can actually run.

## What works well
- Nothing about the product could be observed, because no command reached the program.

## Note on ambiguity
- The story says the program takes no options and prints PPM to standard output. That matches the allowed command `cargo run --release`; no ambiguity there. The only blocker is the missing toolchain in the runner.
