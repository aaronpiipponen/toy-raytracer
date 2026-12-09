# Report B: command-line/reject-a-bad-option

## Steps and results
- Step: Run `~/.cargo/bin/cargo run --release -- --bogus`
  Result: pass
  Actual: exit code 2, standard output empty, no render happened (only Cargo's own `Finished`/`Running` lines precede the program's message on stderr, as they do for every `cargo run`).

- Step: Read the standard error of that run
  Result: pass
  Actual: first program line `error: unexpected argument --bogus`, next line the usage line `usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]`, which lists all five options.

- Step: Run `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --format jpeg --output /tmp/opencode/user-test.jpg`
  Result: pass
  Actual: exit code 2, stdout empty, stderr `error: --format must be png or ppm, got jpeg` followed by the usage line. No fallback to another format.

- Step: Run `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 0 --output /tmp/opencode/user-test-zero.png`
  Result: pass
  Actual: exit code 2, stdout empty, stderr `error: --samples must be at least 1, got 0` followed by the usage line.

## What works well
- Every rejection exits with status 2, prints nothing to standard output, and leaves a single clear `error:` line naming the offending value plus the usage line, so unknown options and bad values are refused identically.
- Messages name the actual received value (`got jpeg`, `got 0`), which makes the fix obvious.
- The usage line enumerates options with their argument placeholders and the format's allowed values (`png|ppm`), so it doubles as short help.
- No output file is produced on a rejected run, since validation precedes rendering.

## Improvements
- Cargo's `Finished` and `Running` lines appear on stderr before the program's error, so a script capturing stderr sees three lines rather than the two the story describes. That is `cargo run` behavior and would disappear with a direct `target/release/toy-raytracer` invocation; the program itself is clean.
