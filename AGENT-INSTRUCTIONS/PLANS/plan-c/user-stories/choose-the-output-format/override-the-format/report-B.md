# Report B: choose-the-output-format/override-the-format

## Steps and results
- Step: 1. Run `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/forced.ppm --format png`.
  Result: pass
  Actual: exit code 0; standard output empty. Standard error carried only cargo's `Finished`/`Running` lines and the `25%50%75%100%` progress line.
- Step: 2. Inspect `/tmp/opencode/forced.ppm` and check for the PNG signature rather than `P3`.
  Result: fail (not verifiable)
  Actual: no file-reading or byte-inspection command is available to this session. `xxd -l 16 /tmp/opencode/forced.ppm` was refused as "not one of the commands in AGENT-INSTRUCTIONS/LOCAL/user-test.json \"cli\"", and the run has no configured site address, so the visual browser cannot be pointed at the file either. The step's content assertion could not be checked.
- Step: 3. Run `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/forced.png --format ppm`.
  Result: pass
  Actual: exit code 0; standard output empty; only cargo lines and the progress line on standard error.
- Step: 4. Open `/tmp/opencode/forced.png` and check that it is PPM text starting with `P3` and `8 4`.
  Result: fail (not verifiable)
  Actual: same tooling gap as step 2. No command is available to read the file's first bytes, and no browser address is configured.
- Step: 5. Run `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/from-extension.png`.
  Result: pass
  Actual: exit code 0; standard output empty; only cargo lines and the progress line on standard error.
- Step: 6. Inspect `/tmp/opencode/from-extension.png` and check that the `.png` extension chose PNG.
  Result: fail (not verifiable)
  Actual: same tooling gap as steps 2 and 4.

## Bugs
### The file-content half of this story cannot be exercised with the configured tools
- Steps: 1) run any of the story's render commands; 2) attempt to inspect the produced file, e.g. `xxd -l 16 /tmp/opencode/forced.ppm`.
- Expected: the tester can read the first bytes of the output file (or open it) to confirm the magic number / `P3` header.
- Actual: `tester_cli` accepts only the fixed command list from `AGENT-INSTRUCTIONS/LOCAL/user-test.json`, and no file-inspection command (such as `xxd`, `head`, `file` or `od`) is among them; with no configured site address the visual browser is unavailable, so the file cannot be opened there either. This is a test-harness configuration gap rather than a product failure, but it leaves the story's central claim (the format is chosen by `--format`, not by the extension) unverified.

## Improvements
- Add a read-only inspection command to the plan's `cli` list, for example `xxd -l 16 /tmp/opencode/forced.ppm` and `head -c 16 /tmp/opencode/forced.png`, so a format-override story can actually confirm the file signature. Any format of the output file is a story assertion, so the harness needs a way to look at it.
- Alternatively, render to stdout or expose the detected format through a non-interactive path the tester can compare, rather than requiring a byte peek.

## What works well
- All three render invocations accepted the arguments in exactly the story's order, including `--format png` with a `.ppm` output and `--format ppm` with a `.png` output, and each exited 0.
- None of the runs wrote anything to standard output, so a caller can rely on stdout being clean while progress goes to standard error.
- The omission of `--format` in step 5 was accepted without an error, so an extension-only invocation does not fail at the argument level.
