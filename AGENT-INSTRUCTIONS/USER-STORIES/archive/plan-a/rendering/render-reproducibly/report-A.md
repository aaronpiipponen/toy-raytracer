# Report A: rendering/render-reproducibly

## Steps and results
- Step: Run the project's own checks with `cargo test`.
  Result: fail
  Actual: exit code 127, stderr `/bin/sh: cargo: command not found`. No tests ran.
- Step: Build the project with `cargo build`.
  Result: fail
  Actual: exit code 127, stderr `/bin/sh: cargo: command not found`. No build attempted.
- Step: Render the picture with `cargo run --release`.
  Result: fail
  Actual: exit code 127, stderr `/bin/sh: cargo: command not found`. No render produced.

## Bugs
### Cargo toolchain is not on the tester's PATH
- Steps: run any of `cargo test`, `cargo build` or `cargo run --release` through `tester_cli`.
- Expected: each command runs the Rust toolchain from the plan worktree; `cargo test` exits 0 with the project's tests passing, `cargo build` compiles, and `cargo run --release` prints a PPM image to standard output.
- Actual: every command exits 127 with `/bin/sh: cargo: command not found` on stderr. The shell that `tester_cli` invokes has no `cargo` on its `PATH` (and the binary is not found in any default location reachable from that shell).

## Improvements
- Make the Rust toolchain available on the `PATH` of the shell that `tester_cli` uses (for example by installing/activating it for the test user, or by sourcing the toolchain environment before running the configured commands). As configured, no CLI story in this plan can be exercised.

## What works well
- `tester_cli` itself worked: it accepted each of the three configured commands, ran them in the plan worktree and returned the real exit code and output, so the failure is an environment gap rather than a tool refusal.

## Note on scope
Because the toolchain was unreachable, I could not observe whether the two renders are byte-identical, whether the seed is honoured, or whether the tests pass. This report judges only what the environment allowed; the reproducibility claim in the story is untested here.
