# Report B: start-the-program/build-the-program

## Steps and results
- Step: Run `cargo build` (first invocation)
  Result: fail (blocked by environment)
  Actual: Exit code 127. Standard output empty. Standard error: `/bin/sh: cargo: command not found`. The command never reached Cargo, so no build could be observed.
- Step: Run `cargo build` (second invocation)
  Result: fail (blocked by environment)
  Actual: Exit code 127. Standard output empty. Standard error: `/bin/sh: cargo: command not found`. Same as the first invocation; the second-build behaviour could not be exercised.
- Step: Run `cargo build` (third invocation)
  Result: fail (blocked by environment)
  Actual: Exit code 127. Standard output empty. Standard error: `/bin/sh: cargo: command not found`. Same as before.

## Bugs
### The configured CLI environment cannot find `cargo`
- Steps: Run any configured command, e.g. `cargo build` (also `cargo test`), from the project root via `tester_cli`.
- Expected: The command runs and Cargo's build/test output is returned.
- Actual: `/bin/sh: cargo: command not found`, exit code 127. Cargo is not installed or not on `PATH` in the environment `tester_cli` uses.

## Improvements
- Ensure the CLI test environment has the Rust toolchain installed and on `PATH` (e.g. `~/.cargo/bin` exported) so the `cargo build` / `cargo test` / `cargo run --release` commands in the story can actually run.

## What works well
- The `tester_cli` tool returned the exit code, stdout and stderr clearly, which made the missing-toolchain cause unambiguous.

## Note
The entire story could not be verified because the toolchain is absent. No step reached Cargo; the pass/fail criteria (exit status 0, empty stdout, Cargo's normal build lines ending with a success line and no `error` line) could not be assessed. This is an environment/configuration gap, not evidence that the project itself fails to build.
