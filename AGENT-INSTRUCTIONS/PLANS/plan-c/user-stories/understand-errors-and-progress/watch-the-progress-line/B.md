# Watch the progress line

Run every step from the project root.

1. Run
   `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 1 --output /tmp/opencode/progress.png`.
   - Expected: the command exits with status 0.
   - Expected: while it runs, a progress percentage appears on the terminal and climbs toward 100%.
   - Expected: the progress updates on a single line, each update replacing the previous one rather
     than adding a new line.
   - Expected: the last progress value is 100% and the line is finished with a newline, so any later
     output starts on its own line.
2. Check the command's standard output.
   - Expected: standard output contains nothing. Progress and errors go only to standard error.
3. Open `/tmp/opencode/progress.png`.
   - Expected: the image is complete and correct; the progress reporting did not damage it.
