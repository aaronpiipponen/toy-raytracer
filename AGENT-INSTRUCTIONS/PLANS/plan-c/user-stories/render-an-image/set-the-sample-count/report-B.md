# Report B: render-an-image/set-the-sample-count

## Steps and results
- Step: Run `~/.cargo/bin/cargo run --release -- --width 120 --height 60 --samples 1 --output /tmp/opencode/samples-1.png`
  Result: pass
  Actual: exit code 0; stdout empty; stderr holds the build/run lines and a 1%–100% progress bar.

- Step: Run `~/.cargo/bin/cargo run --release -- --width 120 --height 60 --samples 16 --output /tmp/opencode/samples-16.png`
  Result: pass (exit status); timing expectation unverified
  Actual: exit code 0; stdout empty; stderr holds the build/run lines and the same 1%–100% progress bar. `tester_cli` reports exit code and output only, not a duration, so "noticeably longer than the `--samples 1` run" could not be measured.

- Step: Open both files side by side and compare size, scene and pixels
  Result: unverified
  Actual: no tool can open the generated files. `tester_browser_navigate` to `file:///tmp/opencode/samples-1.png` was refused with "this user test has no base_url in AGENT-INSTRUCTIONS/LOCAL/user-test.json; its stories run CLI checks", and `tester_cli` only runs the listed commands (no file-inspection command). Both renders exited 0 and reported 100% progress, but the 120x60 dimensions and the pixel-identical claim (and the "no visible difference" claim) were not checked.

- Step: Run `~/.cargo/bin/cargo run --release -- --width 120 --height 60 --output /tmp/opencode/samples-default.png`
  Result: pass (exit status); image expectation unverified
  Actual: exit code 0; stdout empty; stderr holds the build/run lines and the progress bar. The third image's existence and its identity with the other two (and the implied default of 16 samples) were not checked, for the same reason as step 3.

## Bugs
None observed. Every CLI invocation the story named exited with status 0.

## Improvements
- `tester_cli` should report a duration (or the test harness should allow a timing wrapper), otherwise a story expectation like "takes noticeably longer" can never be judged by a tester.
- For image stories, the tester needs a way to read/inspect generated artifacts (image viewer or a file-inspection command), or the story's visual steps should be replaced by a checkable artifact comparison the runner can perform.

## What works well
- `--samples 1`, `--samples 16` and the default all completed with exit code 0 and empty standard output, as the story requires.
- The command line accepts `--samples` in combination with `--width`, `--height` and `--output` without complaint.
