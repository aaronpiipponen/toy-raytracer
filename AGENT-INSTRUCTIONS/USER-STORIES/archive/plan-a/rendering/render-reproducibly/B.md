# Render reproducibly - detailed steps

Run the commands from the project directory. Save each render's output if your tool keeps the
command output, so the two runs can be compared.

1. Run the project's own checks.
   - Command: `~/.cargo/bin/cargo test`
   - Expected: exit code 0, every check passes, and none fails.

2. Render once and record the output.
   - Command: `~/.cargo/bin/cargo run --release`
   - Expected: exit code 0, a PPM image that starts with `P3`, then `200 100`, then `255`, and ends
     normally. Note the first ten pixel lines, the last ten pixel lines and the total number of
     lines.

3. Render a second time.
   - Command: `~/.cargo/bin/cargo run --release`
   - Expected: exit code 0 with the same image. The first ten pixel lines and the last ten pixel
     lines are exactly the same as in the first run, and the total number of lines is the same.

4. Confirm the two images match.
   - Expected: the two runs print identical bytes. Nothing varies between runs, because the
     randomness is seeded with one fixed value. Any difference between the two outputs is a defect.
