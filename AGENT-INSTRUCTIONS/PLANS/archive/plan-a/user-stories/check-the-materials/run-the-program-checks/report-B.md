# Report B: check-the-materials/run-the-program-checks

## Steps and results
- Step: Run `cargo test`.
  Result: fail
  Actual: exit code 127, stdout empty, stderr `/bin/sh: cargo: command not found`. No checks ran, so no summary line appeared. Steps 2-4 could not be judged.

## Bugs
### The configured check command cannot run in the test environment
- Steps: `tester_cli` with command `cargo test` (also reproduced with `cargo build`).
- Expected: the command finds the Rust toolchain and runs the test suite, finishing with exit code 0.
- Actual: exit code 127 and stderr `/bin/sh: cargo: command not found`. `cargo` is not on the PATH of the shell that `tester_cli` uses, so the program's checks cannot be executed at all.

## Improvements
- Make the Rust toolchain reachable from the shell `tester_cli` runs (install it and/or add its bin directory to PATH), or point the CLI configuration at the absolute path of the `cargo` binary, so the story's checks can actually run.
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` `cli` entries could be validated at setup time: a command whose executable is missing should be flagged as a configuration gap before a story is dispatched to a tester.

## What works well
- The `tester_cli` tool itself ran both commands and returned the exact exit code and stderr, which made the environment gap unambiguous.
