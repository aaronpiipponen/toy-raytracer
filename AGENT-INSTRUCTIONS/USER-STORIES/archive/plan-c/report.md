# User test: plan-c

## Coverage
| Story | A | B |
|---|---|---|
| check-the-program/run-the-automated-checks | fail | fail |
| start-the-program/build-the-program | fail | fail |
| start-the-program/run-the-default-render | fail | fail |

## Problems
### P1 `cargo` is not available to the tester CLI, so the automated checks cannot run
- Story: check-the-program/run-the-automated-checks (A, B)
- Steps: From the project root, run `cargo test` (A also tried `cargo build` and `cargo run --release`; B also re-ran `cargo test` and `cargo build`).
- Expected: `cargo test` exits with status 0 and reports the checks passed with none failed; `cargo build` and `cargo run --release` run normally.
- Actual: Every command exits 127 with `/bin/sh: cargo: command not found`; no tests, build or program output is produced.
- Kind: non-interactive
- Status: candidate

### P2 `cargo` is not available to the tester CLI, so the program cannot be built
- Story: start-the-program/build-the-program (A, B)
- Steps: From the project root, run `cargo build` (repeated in B; A also ran `cargo test` and `cargo run --release`).
- Expected: `cargo build` exits with status 0, standard output empty, and standard error ends with a successful build line containing no `error`.
- Actual: Exit code 127 with `/bin/sh: cargo: command not found`; no Cargo output, so the build result cannot be observed.
- Kind: non-interactive
- Status: candidate

### P3 `cargo` is not available to the tester CLI, so the default render cannot start
- Story: start-the-program/run-the-default-render (A, B)
- Steps: From the project root, run `cargo run --release` (repeated; A also ran `cargo build` and `cargo test`).
- Expected: `cargo run --release` exits with status 0, standard output empty, and standard error shows a progress line climbing to `100%` and ending with a line break.
- Actual: Exit code 127 with `/bin/sh: cargo: command not found`; the program never starts, so completion and progress output cannot be observed.
- Kind: non-interactive
- Status: candidate
