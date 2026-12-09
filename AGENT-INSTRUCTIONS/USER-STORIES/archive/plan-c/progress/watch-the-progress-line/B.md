# Steps

Run every command from the project folder, with `tester_cli`.

1. Run
   `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/user-test.png`
   Expected: the command exits with status 0. Standard output is empty.

2. Read the standard-error output of that run.
   Expected: it shows a percentage that starts low and rises through intermediate values to `100%`.
   The values arrive as a single line that is rewritten, so the captured text contains carriage
   returns between percentages rather than one percentage per line.

3. Check the end of the standard-error output.
   Expected: the last percentage is followed by a newline, so the line is terminated and nothing is
   glued onto it.

4. Run
   `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --format ppm --output /tmp/opencode/user-test.ppm`
   and read its standard error.
   Expected: the same rising percentage to `100%` appears for the PPM output too, and standard output
   is again empty. Progress is reported for both formats and never on standard output.
