# Force the format regardless of the file name

Run every step from the project root.

1. Run
   `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/forced.ppm --format png`.
   - Expected: the command exits with status 0.
   - Expected: standard output is empty.
2. Inspect `/tmp/opencode/forced.ppm`.
   - Expected: despite the `.ppm` name, it is a PNG image. An image viewer opens it as a normal
     PNG, and a binary peek shows the PNG signature rather than the text `P3`.
3. Run
   `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/forced.png --format ppm`.
   - Expected: the command exits with status 0.
4. Open `/tmp/opencode/forced.png` in a text editor.
   - Expected: despite the `.png` name, it is PPM text beginning with `P3` and `8 4`.
5. Run
   `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/from-extension.png`.
   - Expected: the command exits with status 0.
6. Inspect `/tmp/opencode/from-extension.png`.
   - Expected: with no explicit `--format`, the `.png` extension chooses PNG, and the file opens as
     a PNG image.
