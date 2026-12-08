# Report an output path it cannot write

Run every step from the project root.

1. Run
   `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /no-such-toy-raytracer-folder/image.png`.
   - Expected: the command exits with a non-zero status.
   - Expected: standard error shows a clear error naming the failed output path and the reason it
     could not be written.
   - Expected: the error is a normal report, not a crash. There is no panic message or backtrace.
   - Expected: standard output is empty.
2. Confirm no file was written at that path.
   - Expected: `/no-such-toy-raytracer-folder/image.png` does not exist.
