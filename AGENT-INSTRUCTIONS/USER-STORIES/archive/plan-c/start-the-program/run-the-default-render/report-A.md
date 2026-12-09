# Report A: start-the-program/run-the-default-render

## Steps and results
- Step: Run the program the simplest way a new user would, with no options: `cargo run --release`
  Result: fail
  Actual: Exit code 127. stdout empty. stderr: `/bin/sh: cargo: command not found`. The render never starts, so completion, empty ordinary output, and progress reaching the end cannot be observed.
- Step: Confirm the toolchain is reachable at all: `cargo build`
  Result: fail
  Actual: Exit code 127. stderr: `/bin/sh: cargo: command not found`.
- Step: Confirm the test runner is reachable at all: `cargo test`
  Result: fail
  Actual: Exit code 127. stderr: `/bin/sh: cargo: command not found`.
- Step: Repeat the default render (explore by running more than once): `cargo run --release`
  Result: fail
  Actual: Same result, exit code 127, stderr: `/bin/sh: cargo: command not found`. The failure is consistent, not transient.

## Bugs
### The tester CLI cannot find `cargo`
- Steps: Run any of the story's allowed commands, e.g. `cargo run --release` (reproduced with `cargo build` and `cargo test` too).
- Expected: `cargo` is on the shell's `PATH`, so the command runs and the program starts its default render.
- Actual: `/bin/sh` reports `cargo: command not found` and exits 127. Every allowed command fails before the program is reached, so none of the story's expected results (completion, empty ordinary output, progress reaching the end) can be checked.

## Improvements
- Make the Rust toolchain reachable from the shell the tester CLI uses (for example put `cargo` on `PATH`, or add its location such as `~/.cargo/bin` to the environment the command runs in). Until then this story is untestable through the configured commands.

## What works well
- Nothing could be exercised: all three allowed commands stopped at the shell before reaching the program.
