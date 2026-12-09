# Report B: output/save-a-ppm-image

## Steps and results

- Step: Run `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --format ppm --output /tmp/opencode/user-test.ppm`
  Result: pass
  Actual: Exit code 0. Standard output was empty. Standard error carried the cargo build line, the `Running ...` line and the render progress percentages from `2%` through `100%`, ending on a fresh line after `100%`.

- Step: Run `sed -n '1,2p' /tmp/opencode/user-test.ppm`
  Result: pass
  Actual: Exit code 0. It printed two lines: first line exactly `P3`, second line exactly `80 40`.

- Step: Note the ending of the output path in step 1
  Result: pass
  Actual: The path ends in `.ppm` and the file begins with the plain-text netpbm magic `P3` followed by the ASCII header line `80 40`, so the file is plain text rather than a binary image, matching the explicit `--format ppm` choice.

- Step: Look again at the output of step 1
  Result: pass
  Actual: Standard output contains no part of the picture and no percentage. The only progress percentages appear on standard error, and the picture content goes to the named file.

## What works well

- The explicit `--format ppm` produced exactly the requested PPM: `P3` plain-text magic and an `80 40` size header matching `--width 80 --height 40`.
- Standard output stayed clean (empty) while all progress feedback went to standard error, so a redirect of stdout would not pollute the image file.
- Progress reporting reached `100%` and terminated on a fresh line, leaving the terminal ready.
