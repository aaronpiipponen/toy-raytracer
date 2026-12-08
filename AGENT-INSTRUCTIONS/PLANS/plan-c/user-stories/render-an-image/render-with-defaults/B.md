# Render the scene with no options

Run every step from the project root.

1. Run `~/.cargo/bin/cargo run --release` and wait for it to finish.
   - Expected: the command exits with status 0.
   - Expected: while it runs, standard error shows a progress percentage that rises to 100% and
     ends on a new line.
   - Expected: standard output is empty. No image bytes and no text appear there.
2. Look in the project root for the file `render.png`.
   - Expected: the file exists and has just been written by this run.
3. Open `render.png` in an image viewer.
   - Expected: it opens as a normal colour image and is 400 by 200 pixels.
   - Expected: it shows the fixed scene — a sphere in the middle and a ground plane against a blue
     sky gradient.
