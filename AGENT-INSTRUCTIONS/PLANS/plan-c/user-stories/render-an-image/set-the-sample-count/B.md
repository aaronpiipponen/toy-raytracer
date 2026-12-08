# Choose how many samples each pixel takes

Run every step from the project root.

1. Run
   `~/.cargo/bin/cargo run --release -- --width 120 --height 60 --samples 1 --output /tmp/opencode/samples-1.png`.
   - Expected: the command exits with status 0 and finishes quickly.
   - Expected: standard output is empty.
2. Run
   `~/.cargo/bin/cargo run --release -- --width 120 --height 60 --samples 16 --output /tmp/opencode/samples-16.png`.
   - Expected: the command exits with status 0.
   - Expected: it takes noticeably longer than the `--samples 1` run.
3. Open both files side by side.
   - Expected: both are 120 by 60 and show the same scene.
   - Expected: the two images look identical. A higher sample count currently buys no visible
     difference because there is no jitter or scattering yet.
4. Run
   `~/.cargo/bin/cargo run --release -- --width 120 --height 60 --output /tmp/opencode/samples-default.png`.
   - Expected: the command exits with status 0 and produces a third image that also looks identical
     to the other two. The default sample count is 16.
