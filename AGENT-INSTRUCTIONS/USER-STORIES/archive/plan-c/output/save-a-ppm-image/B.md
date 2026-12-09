# Steps

Run every command from the project folder, with `tester_cli`.

1. Run
   `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --format ppm --output /tmp/opencode/user-test.ppm`
   Expected: the command exits with status 0. Standard output is empty, and standard error carries
   the render progress and then ends on a fresh line.

2. Run `sed -n '1,2p' /tmp/opencode/user-test.ppm`
   Expected: the command exits with status 0 and prints two lines. The first line is exactly `P3`.
   The second line is exactly `80 40`, so the file header describes the size that was asked for and
   the format came from `--format ppm`.

3. Note the ending of the output path in step 1.
   Expected: the file is plain text, not a binary image, which matches the explicit PPM choice.

4. Look again at the output of step 1.
   Expected: no part of the picture and no percentage appears on standard output; the picture is
   only in the named file and the percentage only on standard error.
