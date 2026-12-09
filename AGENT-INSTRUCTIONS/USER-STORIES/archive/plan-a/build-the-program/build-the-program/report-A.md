# Report A: build-the-program/build-the-program

## Steps and results
- Step: Ran `/home/opc/.cargo/bin/cargo build` (first time).
  Result: pass
  Actual: Exit code 0. Cargo reported only `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.01s`. No compiler warnings or errors, no build script output.
- Step: Ran `/home/opc/.cargo/bin/cargo build` again (second time), back to back.
  Result: pass
  Actual: Exit code 0. Cargo reported `Blocking waiting for file lock on package cache`, `Blocking waiting for file lock on shared package cache` and `Finished \`dev\` profile ... in 0.01s`. The lock messages are Cargo waiting on concurrent invocations, not an error; the build still finished cleanly.
- Step: Ran `/home/opc/.cargo/bin/cargo test`.
  Result: pass
  Actual: Exit code 0. 12 tests ran, `12 passed; 0 failed; 0 ignored`. Cargo reported `Finished \`test\` profile [unoptimized + debuginfo] target(s) in 0.01s` and ran `target/debug/deps/toy_raytracer-95dbd28f4c92a4c7`. No warnings.
- Step: Ran `/home/opc/.cargo/bin/cargo run --release` to confirm the built program runs.
  Result: pass
  Actual: Exit code 0. Cargo reported `Finished \`release\` profile [optimized] target(s) in 0.01s` and ran `target/release/toy-raytracer`. Standard output began with a valid plain PPM header `P3`, `200 100`, `255`, followed by RGB triples in the 0-255 range (large output was truncated by the tool, but the header and the start of the pixel data were well-formed).
- Step: Ran `/home/opc/.cargo/bin/cargo build` a third time.
  Result: pass
  Actual: Exit code 0, `Finished \`dev\` profile ... in 0.01s`. Consistent with the earlier runs.

## Ambiguities
- The story's goal is to "see that it compiles cleanly", which most directly means a cold compile showing no warnings. The target directory was already built when the session started, so every `cargo build` was incremental (`Finished ... in 0.01s`, and on one run `Fresh`-level work only). A warning-free cold compile could not be observed because the only permitted commands are `build`, `test` and `run`, and there is no way to force a rebuild (no `cargo clean` or file touch available). The incremental builds and the test/run profiles were all warning-free, but this is weaker evidence than a from-scratch build.

## Improvements
- Nothing product-side observed. For future testing of this story, making a cold build observable (e.g. allowing `cargo clean` first, or running the test in a fresh target directory) would let the "compiles cleanly" claim be verified against a full compile rather than an incremental one.

## What works well
- `cargo build` exits 0 with no errors or warnings on every invocation.
- `cargo test` builds the test profile cleanly and all 12 unit tests pass.
- `cargo run --release` builds and runs, and emits a well-formed `P3` 200x100 PPM image on standard output with no extra chatter on stdout before the header.
- Repeat invocations are stable: the same clean `Finished` line, consistently fast, and no spurious diagnostics.
