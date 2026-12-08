# Report B: rendering/see-the-three-materials

## Steps and results
- Step: 1a - `cargo build`
  Result: fail
  Actual: exit code 127. stderr: `/bin/sh: cargo: command not found`. No build output.
- Step: 1b - `cargo run --release`
  Result: fail
  Actual: exit code 127. stderr: `/bin/sh: cargo: command not found`. No image was rendered, so the `P3` / `200 100` / `255` header could not be checked.
- Step: 1c - `cargo test` (run to confirm the failure is environment-wide)
  Result: fail
  Actual: exit code 127. stderr: `/bin/sh: cargo: command not found`.
- Steps: 2-6 - inspect the matte red ball, matte floor, metal ball, glass ball and their distinguishability
  Result: fail (not executable)
  Actual: No PPM image exists because the render command could not run, so no pixel values could be read. Every later step depends on step 1.

## Bugs
### The Rust toolchain is not reachable from the test environment
- Steps: run `cargo build` (or `cargo run --release`, or `cargo test`) through `tester_cli`, which executes in the plan worktree.
- Expected: exit code 0 and normal Cargo output, as the story assumes.
- Actual: exit code 127 with `/bin/sh: cargo: command not found`. The command is presumed to be found in an interactive shell but not in the environment `tester_cli` uses (most likely `~/.cargo/bin` or `~/.cargo/env` is missing from `PATH`).

## Improvements
- Make the test environment expose the Rust toolchain on `PATH` (for example source `~/.cargo/env` before the run, or add `$HOME/.cargo/bin`), or give the run configuration an absolute `cargo` path, so the documented commands in the story work unchanged.
- A short preflight in the run setup that checks `cargo --version` would fail fast with a clear message instead of surfacing as a per-story failure.

## Ambiguity
- The story says "Run the commands from the project directory"; the CLI tool runs in the plan worktree. This was taken as the intended project directory, but it could not be confirmed because no command could execute.
