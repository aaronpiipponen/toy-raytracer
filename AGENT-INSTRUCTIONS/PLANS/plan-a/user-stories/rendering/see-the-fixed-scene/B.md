# See the fixed scene - detailed steps

Run each command from the project directory. A PPM image is plain text: a three-line header, then one
line per pixel holding three whole numbers (red, green, blue), each from 0 to 255, with the rows
running from the top of the image to the bottom.

1. Build the program.
   - Command: `~/.cargo/bin/cargo build`
   - Expected: exit code 0, and no error text.

2. Render the fixed scene.
   - Command: `~/.cargo/bin/cargo run --release`
   - Expected: exit code 0. The first three lines of standard output are exactly
     ```
     P3
     200 100
     255
     ```
     They are followed by 20,000 pixel lines (200 across, 100 down). No error text is printed.

3. Check the image shape.
   - Expected: the header says 200 wide, 100 high, maximum 255. Every number after the header is a
     whole number from 0 to 255.

4. Check that the top of the image is sky.
   - Expected: the very first pixel line (top-left corner) is pale blue. Its blue value is 255, its
     green value is near 227 (larger than red), and its red value is near 206. All the top rows are
     pale blue of that kind. These bright mid-tones come from the gamma 2 correction applied on
     output.

5. Check that the edges are averaged, not hard.
   - Expected: where the red ball meets the sky, the values change in partial steps. Boundary pixels
     are a blend of the ball's warm tones and the sky's blue, with a raised blue value and a red
     value between the two, rather than a single hard jump from one pure colour to the other. This is
     the 16 samples averaged inside each pixel.

6. Check the layout of the scene.
   - Expected:
     - the broad red ball covers roughly columns 72 to 129 and rows 22 to 80, with its centre near
       column 100, row 50;
     - the sky and floor meet near row 58 in the middle columns, and below that the image is a
       grey-blue floor whose values are broadly similar, except where the balls stand in front of
       it. For example, the floor near the bottom-left is about (173, 197, 228);
     - the top and the upper corners stay sky.

7. Check that the whole image was printed.
   - Expected: the output does not stop early, the last rows still hold floor colours down to the
     bottom-right corner, and the command ends on its own with exit code 0.
