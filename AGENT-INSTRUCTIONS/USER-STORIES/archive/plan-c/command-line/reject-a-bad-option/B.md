# Steps

Run every command from the project folder, with `tester_cli`.

1. Run `~/.cargo/bin/cargo run --release -- --bogus`
   Expected: the command exits with status 2. Standard output is empty.

2. Read the standard error of that run.
   Expected: one line names the unexpected argument, and a following line is the usage line listing
   `--width`, `--height`, `--samples`, `--output` and `--format`. Nothing renders.

3. Run
   `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --format jpeg --output /tmp/opencode/user-test.jpg`
   Expected: the command exits with status 2. Standard error says the format must be png or ppm and
   prints the usage line, so an unsupported format does not fall back to another one.

4. Run
   `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 0 --output /tmp/opencode/user-test-zero.png`
   Expected: the command exits with status 2. Standard error says the sample count must be at least
   1 and prints the usage line, so a bad value is refused as clearly as an unknown option.
