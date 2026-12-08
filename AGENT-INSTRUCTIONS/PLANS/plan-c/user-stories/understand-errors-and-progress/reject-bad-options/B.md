# Get a clear refusal for bad options and values

Run every step from the project root. Each command names an output file that does not exist yet, so
you can check that a rejected run writes nothing.

1. Run `~/.cargo/bin/cargo run --release -- --nonsense --output /tmp/opencode/reject-unknown.png`.
   - Expected: the command exits with status 2.
   - Expected: standard error shows an error naming the unknown argument and a usage line listing
     the five options.
   - Expected: standard output is empty.
   - Expected: `/tmp/opencode/reject-unknown.png` was not created.
2. Run `~/.cargo/bin/cargo run --release -- --width wide --output /tmp/opencode/reject-width.png`.
   - Expected: the command exits with status 2 and reports an invalid value for the width.
   - Expected: a usage line follows on standard error.
   - Expected: no output file is created.
3. Run `~/.cargo/bin/cargo run --release -- --width 1 --output /tmp/opencode/reject-small.png`.
   - Expected: the command exits with status 2 and reports that the width must be at least 2.
   - Expected: no output file is created.
4. Run `~/.cargo/bin/cargo run --release -- --samples 0 --output /tmp/opencode/reject-samples.png`.
   - Expected: the command exits with status 2 and reports that the sample count must be at least 1.
   - Expected: no output file is created.
5. Run `~/.cargo/bin/cargo run --release -- --format gif --output /tmp/opencode/reject-format.png`.
   - Expected: the command exits with status 2 and reports the unknown format, then shows usage.
   - Expected: no output file is created.
6. Run `~/.cargo/bin/cargo run --release -- --output /tmp/opencode/reject-picture.jpg`.
   - Expected: the command exits with status 2, reports that it cannot derive a format from the file
     name, and suggests passing `--format png|ppm`.
   - Expected: a usage line follows on standard error.
   - Expected: `/tmp/opencode/reject-picture.jpg` was not created.
