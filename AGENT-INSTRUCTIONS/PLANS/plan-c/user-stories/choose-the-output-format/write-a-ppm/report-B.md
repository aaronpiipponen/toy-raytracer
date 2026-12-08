# Report B: choose-the-output-format/write-a-ppm

## Steps and results

- Step: Run step 1 exactly: `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/tiny.ppm`
  Result: pass
  Actual: exit code 0. stderr showed `Finished \`release\` profile ... Running \`target/release/toy-raytracer --width 8 --height 4 --samples 1 --output /tmp/opencode/tiny.ppm\`` followed by progress `25%50%75%100%`. stdout was empty.

- Step: Re-run the same command with `/tmp/opencode/tiny.ppm` already present, to check the overwrite path a second render would take.
  Result: pass
  Actual: exit code 0, same stderr progress, empty stdout, no error about the existing file.

- Step: Open `/tmp/opencode/tiny.ppm` in a text editor and check the `P3` first line, `8 4` size line, `255` max-value line and integer pixel triples.
  Result: not verifiable
  Actual: no tool available can read the file. The run has no `base_url`, so `tester_browser_navigate` refused with "this user test has no base_url in AGENT-INSTRUCTIONS/LOCAL/user-test.json; its stories run CLI checks". `tester_cli` accepts only the listed cargo commands; `head -c 400 /tmp/opencode/tiny.ppm` was refused with "is not one of the commands in AGENT-INSTRUCTIONS/LOCAL/user-test.json \"cli\"". So the header (`P3`, `8 4`, `255`) and the pixel triples could not be inspected at all.

- Step: Open `/tmp/opencode/tiny.ppm` in an image viewer that supports PPM.
  Result: not verifiable
  Actual: same reason. No browser context exists for this run and no viewer is reachable, so whether the file shows the 8 by 4 sphere-and-sky scene could not be observed.

## Bugs

No product bug could be observed. The write path runs cleanly, but this story's real assertions (file header and viewable content) were unreachable with the tools configured for the run, so a silent format failure (for example a PNG written to a `.ppm` path) would not have been detected either.

## Improvements

- Add a read-only inspection command to this story's `cli` list, such as `head -c 400 /tmp/opencode/tiny.ppm` or `cat /tmp/opencode/tiny.ppm`. As configured, steps 2 and 3 of the PPM story cannot be tested at all, which is the story's whole point.
- Or give the run a `base_url` and expose the output directory over HTTP, so a browser step can load `tiny.ppm` and confirm the 8 by 4 scene renders.

## What works well

- The 8 by 4, 1-sample render to a `.ppm` path exits 0.
- stderr progress rises to 100% (`25%50%75%100%`).
- stdout stays empty, so pixel data is not dumped to the console.
- Re-running over an existing `/tmp/opencode/tiny.ppm` succeeds without an error.
