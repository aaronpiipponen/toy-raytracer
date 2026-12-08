# User test: plan-a

## Coverage
| Story | A | B |
|---|---|---|
| rendering/render-reproducibly | fail | fail |
| rendering/see-the-fixed-scene | fail | fail |
| rendering/see-the-three-materials | fail | fail |

## Problems
### P1 The Rust toolchain is not on the tester shell's PATH, so no story command runs
- Story: rendering/render-reproducibly, rendering/see-the-fixed-scene, rendering/see-the-three-materials (A and B)
- Steps: Through `tester_cli` in the plan worktree, run any of the stories' configured commands: `cargo test`, `cargo build` or `cargo run --release`. Every A and B run reached this same point first; none got past it, so no later check in any story could be attempted.
- Expected: `cargo` resolves in the shell `tester_cli` uses; `cargo test` exits 0 with the project's tests passing, `cargo build` compiles, and `cargo run --release` prints the PPM image (header `P3` / `200 100` / `255`, then pixel data) and exits 0.
- Actual: every command exits 127 with stderr `/bin/sh: cargo: command not found`. No test, build or render output is produced, so no story goal (byte-identical repeat renders, the fixed scene's layout and gamma-corrected tones, or the four distinguishable surfaces) could be observed. The reports judge this as a test-environment gap, not a product result.
- Kind: non-interactive
- Status: candidate
