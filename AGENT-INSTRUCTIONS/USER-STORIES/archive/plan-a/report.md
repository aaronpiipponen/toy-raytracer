# User test: plan-a

## Coverage
| Story | A | B |
|---|---|---|
| check-the-materials/run-the-program-checks | fail | fail |
| render-the-scene/render-the-fixed-scene | fail | fail |

## Problems

### P1 The tester shell cannot find `cargo`
- Story: check-the-materials/run-the-program-checks (A, B); render-the-scene/render-the-fixed-scene (A, B)
- Steps: Run the story's commands through `tester_cli` — `cargo test` (and `cargo build`) for the checks story, `cargo run --release` (and `cargo build`, `cargo test`) for the render story.
- Expected: the Rust toolchain resolves, the command runs and the program produces its result (test suite finishes with exit code 0 and a `test result: ok. 10 passed; 0 failed` summary; the renderer prints its `P3` / `200 100` / `255` image and exits 0).
- Actual: every command exits 127 with stderr `/bin/sh: cargo: command not found` and no output, so no check, build or render could be exercised. The `tester_cli` shell's `PATH` does not include the Rust toolchain (for example `~/.cargo/bin`), or the toolchain is not installed for that shell. This is an environment/configuration gap in the test harness, not observed product behaviour.
- Kind: non-interactive
- Status: candidate
