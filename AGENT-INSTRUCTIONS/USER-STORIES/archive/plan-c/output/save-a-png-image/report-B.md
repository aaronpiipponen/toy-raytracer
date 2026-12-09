# Report B: output/save-a-png-image

## Steps and results
- Step: Ran `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/user-test.png`
  Result: pass
  Actual: Exit code 0. Standard output empty. Standard error carried the build/run lines and then the render progress (`2%` … `100%`), ending on a fresh line.
- Step: Ran `file /tmp/opencode/user-test.png`
  Result: pass
  Actual: Exit code 0, output `/tmp/opencode/user-test.png: PNG image data, 80 x 40, 8-bit/color RGB, non-interlaced` — the file exists and is a non-empty PNG of the requested size and colour.
- Step: Noted what steps 1 and 2 show together
  Result: pass
  Actual: The `--width 80` and `--height 40` values were honoured, the image was written to the `--output` path, and `--samples 4` was accepted without error.
- Step: Re-checked the output of step 1 for image data on standard output
  Result: pass
  Actual: Standard output was empty; the whole 80 x 40 image goes only to the file.

## What works well
- The PNG is written with the exact dimensions and format requested, and the CLI is silent on stdout, so the output file is the only place the image goes.
- Render progress on stderr reaches 100% and terminates cleanly, returning the prompt on a fresh line.
