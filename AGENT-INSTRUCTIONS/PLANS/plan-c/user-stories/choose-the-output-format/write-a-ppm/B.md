# Write a PPM image

Run every step from the project root.

1. Run
   `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /tmp/opencode/tiny.ppm`.
   - Expected: the command exits with status 0.
   - Expected: standard error shows progress rising to 100%.
   - Expected: standard output is empty.
2. Open `/tmp/opencode/tiny.ppm` in a text editor.
   - Expected: the first line is `P3`.
   - Expected: the next line is `8 4`, the size you asked for.
   - Expected: the following line is `255`, the maximum channel value.
   - Expected: the rest of the file is rows of integers in triples, one triple per pixel.
3. Open `/tmp/opencode/tiny.ppm` in an image viewer that supports PPM.
   - Expected: it opens and shows the same 8 by 4 sphere-and-sky scene.
