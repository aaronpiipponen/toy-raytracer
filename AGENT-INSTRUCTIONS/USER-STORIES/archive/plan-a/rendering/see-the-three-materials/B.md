# See the three materials - detailed steps

Run the commands from the project directory. In the PPM image every pixel is one line of three whole
numbers (red, green, blue), each from 0 to 255, with the rows running from the top of the image to
the bottom. The ball positions below are approximate, enough to find each region while scrolling.

1. Build and render the scene.
   - Command: `~/.cargo/bin/cargo build`
   - Expected: exit code 0, and no error text.
   - Command: `~/.cargo/bin/cargo run --release`
   - Expected: exit code 0, and a PPM image whose header is `P3`, then `200 100`, then `255`.

2. Look at the matte red ball in the middle.
   - Expected: the broad red ball occupies roughly columns 72 to 129 and rows 22 to 80; inside it,
     for example near column 100 and rows 40 to 60, the red value is clearly larger than the green
     and blue values. Its brightness changes gradually from one pixel to the next, with a broader
     lit side and a darker edge, and no small, sharp white highlight.

3. Look at the matte grey-blue floor.
   - Expected: the sky and floor meet near row 58 in the middle columns; below that the floor is
     grey-blue, with the red, green and blue values broadly similar and the blue a little higher.
     For example, the floor near the bottom-left is about (173, 197, 228). The shading changes
     smoothly across the floor, and the balls stand in front of it.

4. Look at the metal ball on the right.
   - Expected: centred near column 141, about 12 pixels across, so roughly columns 129 to 153 and
     rows 50 to 70. Inside it (around column 141, rows 55 to 65) its three values are broadly
     similar rather than strongly coloured, and it carries a bright pale patch and a blue cast from
     the sky it reflects. It looks shiny, unlike the matte red ball: its brightness turns sharply
     and it mirrors the sky instead of shading gently.

5. Look at the glass ball on the left.
   - Expected: centred near column 59, about 12 pixels across, so roughly columns 47 to 71 and rows
     50 to 70. Inside it (around column 59, rows 55 to 65) it is not a flat colour: the sky and
     floor colours continue through it, so it looks like a window onto the scene behind it, with a
     bright rim where the sky reflects. Its interior has no strong tint of its own.

6. Confirm the four surfaces are distinguishable.
   - Expected: the red ball, the grey-blue floor, the metal ball and the glass ball each have the
     appearance described above, and the metal and glass balls are told apart by the metal one
     mirroring the sky and the glass one showing the scene through it.
