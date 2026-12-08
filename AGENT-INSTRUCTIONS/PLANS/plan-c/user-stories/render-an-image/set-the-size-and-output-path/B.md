# Choose the image size and where it is written

Run every step from the project root.

1. Run
   `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 1 --output /tmp/opencode/small.png`.
   - Expected: the command exits with status 0.
   - Expected: standard error shows progress rising to 100%.
   - Expected: standard output is empty.
2. Open `/tmp/opencode/small.png` in an image viewer.
   - Expected: the file exists at exactly that path.
   - Expected: the image is 80 by 40 pixels, not 400 by 200.
   - Expected: it shows the same sphere-and-sky scene, just small.
3. Run
   `~/.cargo/bin/cargo run --release -- --width 123 --height 45 --samples 1 --output /tmp/opencode/odd-size.png`.
   - Expected: the command exits with status 0.
4. Open `/tmp/opencode/odd-size.png`.
   - Expected: the image is 123 by 45 pixels. Width and height are applied independently.
