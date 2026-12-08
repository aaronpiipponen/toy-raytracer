# Report B: rendering/render-reproducibly

**Blocked: the test environment has no `cargo` on `PATH`.**

Every command the story names was run exactly as written through the configured CLI tool and
failed the same way before the product could be exercised:

```
$ cargo test
Exit code: 127
stderr: /bin/sh: cargo: command not found

$ cargo build
Exit code: 127
stderr: /bin/sh: cargo: command not found

$ cargo run --release
Exit code: 127
stderr: /bin/sh: cargo: command not found
```

This is a configuration/environment gap in the test harness, not a product result: no step of the
story reached the program under test. Only the three commands in the story's allowed list may be
run, and none of them can be prefixed or altered to reach a `cargo` outside `PATH`, so the run
cannot proceed from here.

## Steps and results
- Step: Run the project's own checks — `cargo test`
  Result: fail (blocked, not a product failure)
  Actual: exit 127, `/bin/sh: cargo: command not found`. No tests executed.
- Step: Render once and record the output — `cargo run --release`
  Result: fail (blocked)
  Actual: exit 127, `cargo: command not found`. No image produced.
- Step: Render a second time — `cargo run --release`
  Result: fail (blocked)
  Actual: exit 127, `cargo: command not found`. No image produced.
- Step: Confirm the two images match
  Result: fail (not reached)
  Actual: no output to compare, because neither render ran.

## Bugs
### CLI harness cannot find `cargo`
- Steps: Run any of the story's commands, e.g. `cargo test`, through the configured CLI tool.
- Expected: `cargo` resolves and the command runs (exit 0 for `cargo test`).
- Actual: exit 127, `/bin/sh: cargo: command not found`; the shell running the command has no
  `cargo` on `PATH`.

## Improvements
- Make `cargo` reachable on `PATH` for the CLI tool (for example by sourcing the Rust environment or
  adding `~/.cargo/bin` to the harness environment), so any Rust story can run at all.
- When a required toolchain is missing, have the harness report it as an environment error up front
  rather than letting each story command fail with exit 127.
