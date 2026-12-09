# Steps

Run every command from the project folder, with `tester_cli`.

1. Run
   `~/.cargo/bin/cargo run --release -- --output /tmp/opencode/user-test-defaults.png`
   Expected: the command exits with status 0. Standard output is empty, and standard error carries
   the render progress and then ends on a fresh line. No width, height, sample count or format was
   given.

2. Run `file /tmp/opencode/user-test-defaults.png`
   Expected: the command exits with status 0 and reports a PNG image of 400 x 200, 8-bit RGB. The
   default width and height are used, and the PNG format comes from the file's `.png` ending because
   no format was asked for.

3. Note what step 1 and step 2 together show.
   Expected: no size was named, yet the picture is 400 x 200, so the defaults apply when an option
   is left out.
