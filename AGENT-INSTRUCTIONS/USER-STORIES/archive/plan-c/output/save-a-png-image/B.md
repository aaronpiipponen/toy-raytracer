# Steps

Run every command from the project folder, with `tester_cli`.

1. Run
   `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/user-test.png`
   Expected: the command exits with status 0. Standard output is empty. Standard error carries the
   render progress and then ends, so the shell prompt returns on a fresh line.

2. Run `file /tmp/opencode/user-test.png`
   Expected: the command exits with status 0 and reports a PNG image whose size is 80 x 40 and whose
   colour is 8-bit RGB. The file exists and is not empty.

3. Note what step 1 and step 2 together show.
   Expected: the width and height given on the command line are honoured, the picture is written to
   the path given to `--output`, and the sample count is accepted.

4. Look again at the output of step 1.
   Expected: no part of the picture appears on standard output; the file is the only place the image
   goes.
