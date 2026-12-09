# Report A: check-the-program/run-the-automated-checks

## Steps and results
- Step: Run the automated checks with `cargo test`
  Result: fail
  Actual: Exit code 127. `/bin/sh: cargo: command not found`. No tests were run.
- Step: Build the program with `cargo build`
  Result: fail
  Actual: Exit code 127. `/bin/sh: cargo: command not found`. Nothing was built.
- Step: Run the program with `cargo run --release`
  Result: fail
  Actual: Exit code 127. `/bin/sh: cargo: command not found`. Nothing was run.
- Step: Repeat `cargo test` to explore again
  Result: fail
  Actual: Same result on every attempt: exit code 127, `/bin/sh: cargo: command not found`.

## Bugs
### `cargo` is not on the PATH in the test environment
- Steps: run any of `cargo test`, `cargo build`, `cargo run --release` through the tester CLI.
- Expected: `cargo test` runs the project's automated checks and reports passing tests; `cargo build` and `cargo run --release` compile and run the program.
- Actual: Every command fails immediately with exit code 127 and `/bin/sh: cargo: command not found`, so none of the checks can be executed.

## Improvements
- Make the configured CLI environment expose the Rust toolchain (`cargo` on the PATH, or an absolute path to it) so the story's commands can run at all.

## Notes
- This is an environment/configuration gap, not a product behaviour failure. Because `cargo` cannot be invoked, the health of the automated checks could not be judged.
