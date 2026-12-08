# Report B: understand-errors-and-progress/reject-bad-options

## Steps and results

- Step: `~/.cargo/bin/cargo run --release -- --nonsense --output /tmp/opencode/reject-unknown.png`
  Result: pass
  Actual: exit code 2; stdout empty; stderr
  `error: unknown argument: --nonsense` followed by
  `usage: toy-raytracer [--width <pixels>] [--height <pixels>] [--samples <count>] [--output <path>] [--format png|ppm]`.
  The error names the unknown argument and the usage line lists all five options. Whether
  `/tmp/opencode/reject-unknown.png` was left uncreated could not be verified (see Configuration gap).

- Step: `~/.cargo/bin/cargo run --release -- --width wide --output /tmp/opencode/reject-width.png`
  Result: pass
  Actual: exit code 2; stderr `error: invalid value for --width: wide` followed by the usage line;
  stdout empty. File creation not verifiable (see Configuration gap).

- Step: `~/.cargo/bin/cargo run --release -- --width 1 --output /tmp/opencode/reject-small.png`
  Result: pass
  Actual: exit code 2; stderr `error: width must be at least 2: 1` followed by the usage line.
  File creation not verifiable (see Configuration gap).

- Step: `~/.cargo/bin/cargo run --release -- --samples 0 --output /tmp/opencode/reject-samples.png`
  Result: pass
  Actual: exit code 2; stderr `error: samples must be at least 1: 0` followed by the usage line.
  File creation not verifiable (see Configuration gap).

- Step: `~/.cargo/bin/cargo run --release -- --format gif --output /tmp/opencode/reject-format.png`
  Result: pass
  Actual: exit code 2; stderr `error: unknown format: gif` then the usage line. File creation not
  verifiable (see Configuration gap).

- Step: `~/.cargo/bin/cargo run --release -- --output /tmp/opencode/reject-picture.jpg`
  Result: pass
  Actual: exit code 2; stderr
  `error: cannot derive a format from /tmp/opencode/reject-picture.jpg; pass --format png|ppm`
  followed by the usage line. The suggestion names the two formats the story asks for
  (`png|ppm`). File creation not verifiable (see Configuration gap).

## Bugs

None observed. All six rejections produced the promised exit status, error text and usage line.

## Improvements

- Give the tester a read-only way to list an output directory. Every step in this story checks that
  a rejected run writes no file, and none of the provided tools can read the filesystem, so that
  half of each expectation had to be recorded as unverified.

## What works well

- Every rejection exits with status 2 and prints nothing on standard output, so the error path is
  cleanly separated from a successful render.
- Each message states the specific offending value (`--nonsense`, `wide`, `1`, `0`, `gif`) and then
  the same single usage line listing all five options, which makes the failures easy to read and
  consistent.
- The missing-extension case goes beyond the bare error and suggests the concrete fix
  (`pass --format png|ppm`).

## Configuration gap

There is no way to check whether a rejected run created its output file: the CLI allowlist contains
only the story's commands, and this user test has no `base_url`, so the browser tools refuse
(`ls -l /tmp/opencode` was refused as not in `AGENT-INSTRUCTIONS/LOCAL/user-test.json` "cli";
`tester_browser_navigate` reported "this user test has no base_url"). All "no output file is
created / was not created" expectations therefore remain unverified rather than passing or failing.
