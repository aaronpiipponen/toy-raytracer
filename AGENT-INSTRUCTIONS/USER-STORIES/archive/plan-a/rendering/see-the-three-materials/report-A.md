# Report A: rendering/see-the-three-materials

## Steps and results

- Step: Confirm the toolchain and compile the project with `cargo build`.
  Result: fail (blocked before the project is reached)
  Actual: exit code 127, stderr `/bin/sh: cargo: command not found`.

- Step: Run the project's test suite with `cargo test`.
  Result: fail (blocked before the project is reached)
  Actual: exit code 127, stderr `/bin/sh: cargo: command not found`.

- Step: Render the fixed scene with `cargo run --release` and inspect the PPM output to compare the matte red ball, matte grey-blue floor, metal ball, glass ball and blue-white sky by their pixels.
  Result: fail (blocked — no image produced)
  Actual: exit code 127, stderr `/bin/sh: cargo: command not found`. No PPM header or pixel data was returned, so no surface could be inspected.

## Bugs

### The tester CLI environment cannot find `cargo`
- Steps: With tester_cli, run any configured command, for example `cargo build`, `cargo test` or `cargo run --release`.
- Expected: `cargo` resolves and the command compiles, tests or runs the crate (exit code 0 on success).
- Actual: Every command exits 127 with stderr `/bin/sh: cargo: command not found`. The Rust toolchain is not on the PATH the tester CLI's shell uses, so no story step can be exercised.

## Improvements

- Provision the Rust toolchain for tester sessions, or invoke it by an absolute path / source `$HOME/.cargo/env` in the configured `cli` entries so `cargo` resolves.
- A preflight check that runs `cargo --version` before the story would surface this configuration gap instead of reporting it as a product failure.

## What works well

- Nothing could be exercised: the environment stopped every command before the product ran, so no product behavior could be confirmed.

## Notes and ambiguity

- This is the A version (starting context plus goal). The goal — distinguishing the four surfaces by their pixels — could not be attempted because no renderer binary was produced. The report therefore records an environment/configuration gap, not a judgment on the raytracer's rendering.
