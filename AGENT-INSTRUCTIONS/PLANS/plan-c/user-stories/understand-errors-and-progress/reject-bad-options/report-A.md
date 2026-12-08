# Report A: understand-errors-and-progress/reject-bad-options

## Steps and results
- Step: `cargo run --release -- --nonsense --output /tmp/opencode/reject-unknown.png`
  Result: pass
  Actual: exit 2; stdout empty; stderr ends with `error: unknown argument: --nonsense` and `usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]`
- Step: `cargo run --release -- --width wide --output /tmp/opencode/reject-width.png`
  Result: pass
  Actual: exit 2; stdout empty; stderr `error: invalid value for --width: wide` plus the usage line
- Step: `cargo run --release -- --width 1 --output /tmp/opencode/reject-small.png`
  Result: pass
  Actual: exit 2; stdout empty; stderr `error: width must be at least 2: 1` plus the usage line
- Step: `cargo run --release -- --samples 0 --output /tmp/opencode/reject-samples.png`
  Result: pass
  Actual: exit 2; stdout empty; stderr `error: samples must be at least 1: 0` plus the usage line
- Step: `cargo run --release -- --format gif --output /tmp/opencode/reject-format.png`
  Result: pass
  Actual: exit 2; stdout empty; stderr `error: unknown format: gif` plus the usage line
- Step: `cargo run --release -- --output /tmp/opencode/reject-picture.jpg`
  Result: pass
  Actual: exit 2; stdout empty; stderr `error: cannot derive a format from /tmp/opencode/reject-picture.jpg; pass --format png|ppm` plus the usage line

## Improvements
- The program's own error text is good, but it is preceded on stderr by Cargo's build chatter (`Blocking waiting for file lock …`, `Finished \`release\` profile …`, `Running \`target/release/toy-raytracer …\``). Anyone running through `cargo run` sees eight lines of noise before the one line that matters. Since the requirement is that a user reads the message, it is worth noting that the message is only clean when the release binary is invoked directly; nothing in the product can fix Cargo's output, so this is informational rather than a defect.
- An invalid extension message (`cannot derive a format from …; pass --format png|ppm`) is the only error that suggests the fix inline. Adding a similar short hint to the other errors (for example a minimum for `--width`) is unnecessary, as the messages already name the accepted range.

## What works well
- Every bad input produced a non-zero exit (2), an empty standard output and a usage line on standard error, exactly as the story asks.
- Error messages name the offending option and the offending value (`--width wide`, `width must be at least 2: 1`, `samples must be at least 1: 0`, `unknown format: gif`), so the cause is obvious without reading documentation.
- Range errors are worded as a minimum constraint rather than a parse failure, which distinguishes "not a number" from "number too small" — a helpful distinction.
- The usage line lists every option with its value placeholder, including the `png|ppm` choice for `--format`, so it serves as a genuine reminder of the command line.

## Notes and ambiguities
- The "no output file" half of the goal could not be verified directly: the permitted `tester_cli` commands do not include a directory listing or file check, and no story command reads the target path back. Every failing run stopped before rendering (the error is raised while parsing arguments), so no file is expected, but this is inferred from behaviour rather than observed on disk.
