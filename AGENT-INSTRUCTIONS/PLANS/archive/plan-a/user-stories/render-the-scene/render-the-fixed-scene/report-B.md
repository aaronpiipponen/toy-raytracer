# Report B: render-the-scene/render-the-fixed-scene

Blocked: the configured CLI environment cannot find `cargo`, so no part of the
story could be exercised. Every allowed command failed before the program ran,
with exit code 127 and `/bin/sh: cargo: command not found`. This is an
environment/configuration gap, not observed product behaviour; the steps below
are recorded as blocked rather than as product failures.

## Steps and results

- Step: Run `cargo run --release` and check for exit code 0.
  Result: blocked
  Actual: exit code 127, stdout empty, stderr `/bin/sh: cargo: command not found`. The shell running `tester_cli` has no Rust toolchain on `PATH`, so the build/run never started. Cross-checked with `cargo build` and `cargo test`: both return the same exit code 127 and stderr.

- Step: Find the image data start and check the `P3` / `200 100` / `255` header.
  Result: blocked
  Actual: no output was produced, so there is no image data to inspect.

- Step: Check that each visible pixel line holds exactly three whole numbers in 0..255 with no blanks or text.
  Result: blocked
  Actual: no pixel lines produced.

- Step: Check the first pixel line's third number is larger than the first (blue sky at top).
  Result: blocked
  Actual: no pixel line produced.

- Step: Check several later pixel lines stay clean three-number rows.
  Result: blocked
  Actual: no pixel lines produced.

- Step: Check the command ended with exit code 0 and no error report.
  Result: fail (as an environment failure, not a render failure)
  Actual: exit code 127 with stderr `/bin/sh: cargo: command not found`.

## Bugs

### CLI environment has no `cargo` on `PATH`
- Steps: run `cargo run --release` (also `cargo build`, `cargo test`) via the configured CLI tool.
- Expected: the Rust toolchain is invoked, the release build runs, and the renderer prints its `P3` image with exit code 0.
- Actual: `/bin/sh: cargo: command not found`, exit code 127, for all three commands.

This blocks the entire story. It is a configuration issue in the test harness (the shell used by `tester_cli` does not see the Rust toolchain, e.g. `~/.cargo/bin` missing from `PATH`), not evidence about the product's rendering behaviour.

## Improvements

- Make the CLI test environment invoke `cargo` with the toolchain directory on `PATH`, or point the configured commands at an absolute `cargo` path, so render stories can actually run.

## What works well

- Nothing about the product could be exercised, so there is nothing to confirm as working from this run.
