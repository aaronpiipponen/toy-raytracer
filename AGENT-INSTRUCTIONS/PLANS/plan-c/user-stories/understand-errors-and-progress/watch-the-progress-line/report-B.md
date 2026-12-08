# Report B: understand-errors-and-progress/watch-the-progress-line

## Steps and results
- Step: Run `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 1 --output /tmp/opencode/progress.png`.
  Result: pass
  Actual: Exit code 0. stderr contained the Cargo build lines and then the progress sequence `2% 5% 7% 10% ... 100%` with no line breaks between the values, and a newline after `100%`. The percentage climbs from 2% to 100%.
- Step: Check the command's standard output.
  Result: pass
  Actual: stdout was empty; all progress output and the Cargo messages went to stderr.
- Step: Open `/tmp/opencode/progress.png` and check it is complete and correct.
  Result: not verifiable with the tools available
  Actual: There is no `base_url` in `AGENT-INSTRUCTIONS/LOCAL/user-test.json`, so the browser tools refuse (`this user test has no base_url ... its stories run CLI checks`) and no CLI command in the configured list reads or validates an image. The render exited 0 with no error on stderr, which is consistent with a successful write, but the image itself was not inspected. Recorded as an ambiguity, not a pass or a fail.

## Ambiguities
- "Each update replacing the previous one" cannot be confirmed byte-for-byte through `tester_cli`: its output rendering does not expose carriage returns, so the single-line behaviour is inferred from the absence of newlines between the percentage values. That is consistent with single-line updates but not proof of `\r` usage.
- The image-completeness check has no tool path in this CLI-only run (no `base_url`, no image-inspection command).

## Improvements
- Allow a CLI story that writes an image to name a command that reports the file's size/type (for example `file` or `stat`), so the "image is complete" expectation can be checked rather than inferred.
- Surface carriage returns (or render the progress stream as it appears on a terminal) in `tester_cli` output so single-line replacement is directly observable.

## What works well
- Progress is written only to stderr; stdout stays clean.
- The progress percentage climbs monotonically to 100%.
- The final line ends with a newline, so later output would start on its own line.
- The render completes with exit code 0 and no errors for the 80x40, 1-sample render.
