# Report A: start-the-program/build-the-program

## Steps and results
- Step: Build the program with `cargo build`
  Result: fail
  Actual: Exit code 127. `stderr`: `/bin/sh: cargo: command not found`. No Cargo report of any kind, so nothing about whether it compiles cleanly could be observed.
- Step: Run the test suite with `cargo test`
  Result: fail
  Actual: Exit code 127. `stderr`: `/bin/sh: cargo: command not found`.
- Step: Run the program with `cargo run --release`
  Result: fail
  Actual: Exit code 127. `stderr`: `/bin/sh: cargo: command not found`.

## Bugs
### Cargo is not on PATH in the test environment
- Steps: Run any of the story's commands, e.g. `cargo build` via `tester_cli`.
- Expected: Cargo runs and reports a successful compile of the finished program on this branch.
- Actual: `/bin/sh: cargo: command not found`, exit code 127. None of `cargo build`, `cargo test` or `cargo run --release` can start, so the goal of the story (build it and see that it compiles cleanly) cannot be reached.

## Improvements
- Make the Rust toolchain available in the environment the tester commands run in (for example put Cargo on `PATH` for the non-interactive shell `tester_cli` uses, such as `$HOME/.cargo/bin`). The three configured commands are otherwise sufficient and need no change.

## What works well
- Nothing could be exercised: all three configured commands failed before any Cargo output was produced.
