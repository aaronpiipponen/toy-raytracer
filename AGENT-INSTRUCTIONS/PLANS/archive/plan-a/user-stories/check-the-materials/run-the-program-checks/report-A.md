# Report A: check-the-materials/run-the-program-checks

## Steps and results
- Step: Run the project's checks with `cargo test`.
  Result: fail (blocked, not a product result)
  Actual: exit 127, stderr `/bin/sh: cargo: command not found`; no test output.

- Step: Build the program with `cargo build`.
  Result: fail (blocked, not a product result)
  Actual: exit 127, stderr `/bin/sh: cargo: command not found`.

- Step: Run the renderer with `cargo run --release`.
  Result: fail (blocked, not a product result)
  Actual: exit 127, stderr `/bin/sh: cargo: command not found`.

## Bugs
### The Rust toolchain is not reachable from the test environment
- Steps: run any of `cargo test`, `cargo build`, `cargo run --release` through `tester_cli`.
- Expected: `cargo` resolves and the command runs (the checks report pass or a real failure; the build succeeds; the renderer prints or writes the image).
- Actual: `/bin/sh: cargo: command not found` with exit code 127 for every command, so none of the story's checks could be exercised.

## Improvements
- Make the plan's `LOCAL/user-test.json` CLI environment resolve `cargo` (for example by putting the Rust toolchain on PATH or by invoking it through its absolute path), so the configured commands actually reach the project. As it stands the tester cannot produce any product verdict for this story, and a passing run cannot be distinguished from a missing toolchain.

## What works well
- Nothing could be assessed: the commands never started, so neither the material checks (matte scatter, metal reflection drop, glass steep-reflect/head-on-continue), the sky-at-top check nor the seeded-repeatability check could be observed.
