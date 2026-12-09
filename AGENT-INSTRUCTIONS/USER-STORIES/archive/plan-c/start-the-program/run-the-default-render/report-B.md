# Report B: start-the-program/run-the-default-render

Blocker: no command in this story could run. Every configured CLI command fails immediately with
`/bin/sh: cargo: command not found` (exit 127), so the product's behavior could not be observed.
This is a test-harness configuration gap, not product behavior; the story's expected results are
unverified, not failed.

## Steps and results
- Step: Run `cargo run --release` (first default run).
  Result: fail (blocked before the program started)
  Actual: exit code 127; stdout empty; stderr `/bin/sh: cargo: command not found`. No Cargo build
  lines, no progress line, no `100%`, so none of the expected behavior could be checked.
- Step: Run `cargo run --release` again (second default run).
  Result: fail (blocked before the program started)
  Actual: exit code 127; stdout empty; stderr `/bin/sh: cargo: command not found`. Same as the
  first run; no product output to compare.

## Bugs
### Configured CLI cannot find cargo (configuration gap, not product behavior)
- Steps: Run any configured command, e.g. `cargo run --release`, `cargo build` or `cargo test`
  through `tester_cli`.
- Expected: The Cargo toolchain is on `PATH` and the command runs in the plan worktree, so the
  story's expected exit codes and output can be judged.
- Actual: `/bin/sh: cargo: command not found`, exit code 127, for every configured command. The
  user-test CLI configuration (`AGENT-INSTRUCTIONS/LOCAL/user-test.json`) or the environment it
  runs in does not expose the Rust toolchain.

## Improvements
- Point the CLI harness's shell environment at the Cargo toolchain (for example by exporting the
  Rust `PATH` or sourcing the Cargo env in the configured command's environment), then re-run this
  story so the render's progress output and exit codes can actually be verified.

## Notes
- Because the failure is exit 127 with an empty stdout, the story's core expectations (exit 0,
  empty stdout, a stderr progress line climbing to `100%` and ending in a line break) remain
  completely untested. The pass/fail above reflects a harness failure, not a rendering defect.
