# Report A: render-an-image/render-with-defaults

## Steps and results
- Step: From the worktree root, run `~/.cargo/bin/cargo run --release` with no arguments, twice.
  Result: pass
  Actual: Both runs exit 0. Standard output is empty. Standard error carries the Cargo lines and then a progress meter that advances from `0%` to `100%` in 1% steps and ends at `100%`. The second run is identical, so the plain run is deterministic and completes.
- Step: Run `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 1 --output /tmp/opencode/progress.png` to see how progress behaves on a smaller image.
  Result: pass
  Actual: Exit 0, stdout empty, progress on stderr advancing `2%, 5%, 7%, 10% ... 100%` (one step per row of a 40-row image). Progress stays off standard output as the story requires.
- Step: Find and open the image the plain run produced.
  Result: blocked (could not complete with the tools of this run)
  Actual: This user test has no `base_url`, so the browser tools refuse (`this user test has no base_url ... its stories run CLI checks`), and the CLI allow-list contains no file-listing or file-opening command. I could therefore not locate the default output file nor open it to confirm it is a viewable picture. Success is inferred only from exit 0 and the progress reaching `100%`.

## Bugs
### A plain run never says where the image was written
- Steps: Run `~/.cargo/bin/cargo run --release` in the project root and read both streams.
- Expected: A first-time user is told the output file (name and location) so they can find and open it, per the story's "find and open the image it produced".
- Actual: Standard output is entirely empty and standard error only shows Cargo lines and the percentage meter. The run prints no output path, file name, dimensions or format. A first-time user has no information from the run itself about where the picture landed.

## Improvements
- Print a one-line completion message on standard output naming the written file, for example `Wrote image.png (200x100, 100 samples)`; this also gives the first-time user the summary the story implies.
- If the default file name is intentionally fixed, make it discoverable from the run output (the message above covers it) so no documentation lookup is required.

## What works well
- The default run needs no configuration and completes successfully with exit code 0.
- Progress reporting goes to standard error and leaves standard output clean, matching the story's "without putting anything unwanted on standard output".
- The progress meter is consistent and reaches 100%, and the 80x40 probe confirmed the meter adapts to image height and still stays on stderr.

## Ambiguity
- The story assumes the tester can open the produced image, but this run provides neither a browser (`base_url` absent) nor any file-reading CLI command, so image content and default file name could not be verified. Recorded rather than guessed.
