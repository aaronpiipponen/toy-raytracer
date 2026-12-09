# Report B: check-the-program/run-the-automated-checks

## Steps and results
- Step: Run `cargo test` (first run)
  Result: fail
  Actual: Exit code 127, stdout empty, stderr `/bin/sh: cargo: command not found`.
- Step: Run `cargo test` (second run)
  Result: fail
  Actual: Exit code 127, stdout empty, stderr `/bin/sh: cargo: command not found`.
- Step: Run `cargo build` (extra check to confirm the environment)
  Result: fail
  Actual: Exit code 127, stdout empty, stderr `/bin/sh: cargo: command not found`.

## Bugs
### `cargo` is not available to the tester CLI
- Steps: Run `cargo test` (or `cargo build`) from the project root via the configured CLI.
- Expected: Cargo runs the test suite; exit code 0 with a passing summary, or at minimum a genuine test result.
- Actual: The shell reports `/bin/sh: cargo: command not found`, exit code 127. No Cargo or test output is produced, so neither `cargo test` step can be judged against the story's expected result.

## Notes
- Whether `cargo` is missing from the PATH or not installed at all cannot be determined from the permitted CLI commands alone. Either way the tester environment is misconfigured for this story; the test harness needs Cargo on PATH (`~/.cargo/bin` is the usual location).
- No compile error, test failure or panic could be observed because the toolchain never launched. This is an environment/configuration gap, not a product result.
