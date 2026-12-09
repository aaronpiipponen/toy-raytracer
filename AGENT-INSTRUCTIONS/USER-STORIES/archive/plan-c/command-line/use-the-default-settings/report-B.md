# Report B: command-line/use-the-default-settings

## Steps and results
- Step: `~/.cargo/bin/cargo run --release -- --output /tmp/opencode/user-test-defaults.png`
  Result: pass
  Actual: exit code 0. Standard output was empty. Standard error carried the cargo build line, the run line and the render progress from 0% to 100%, ending on a fresh line. No width, height, sample count or format was given.
- Step: `file /tmp/opencode/user-test-defaults.png`
  Result: pass
  Actual: exit code 0. Output: `PNG image data, 400 x 200, 8-bit/color RGB, non-interlaced`. With no size named the default 400 x 200 applied, and the `.png` ending alone selected the PNG format.
- Step: Note what steps 1 and 2 together show
  Result: pass
  Actual: No size or format option was passed, yet the output is a 400 x 200 RGB PNG, so the defaults apply when an option is left out.

## What works well
- A bare `--output` run needed no other option: width, height, sample count and format all took their defaults.
- With no format flag, the `.png` output ending correctly produced PNG data.
- The render progress went from 0% to 100% on one line and terminated on a fresh line, so the terminal was left clean.
- The default 400 x 200 was produced exactly in 8-bit RGB, matching the story.
