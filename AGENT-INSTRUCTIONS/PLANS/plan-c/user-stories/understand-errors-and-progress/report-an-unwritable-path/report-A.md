# Report A: understand-errors-and-progress/report-an-unwritable-path

## Steps and results
- Step: Ran a valid render pointed at an impossible directory: `cargo run --release -- --width 8 --height 4 --samples 1 --output /no-such-toy-raytracer-folder/image.png`
  Result: pass
  Actual: Exit code 1. Nothing written (no such directory). Output on stderr: the render progress reached `25%50%75%100%`, then `error: No such file or directory (os error 2)`. Standard output was empty.
- Step: Ran a control render to a writable path: `cargo run --release -- --width 80 --height 40 --samples 1 --output /tmp/opencode/small.png`
  Result: pass
  Actual: Exit code 0, progress ran to `100%`, no error.

## Bugs
None seen. The unwritable path produced a non-zero exit (1) and did not crash or claim success.

## Improvements
- The write error does not name the path it could not write. `error: No such file or directory (os error 2)` leaves the user to infer which of the run's outputs failed. Saying e.g. `error: could not write /no-such-toy-raytracer-folder/image.png: No such file or directory` would make the failure self-explanatory.
- On a write failure the progress indicator still runs to `100%` before the error appears, because the render completes and the failure happens at write time. That is expected for this design, but a short note such as "rendering done; writing output failed" would stop the 100% from reading as success.

## What works well
- The unwritable path exits non-zero (1), so a script can detect the failure.
- The error is printed on stderr while stdout stays clean, which separates the diagnostic from the image bytes.
- The diagnostic is a single clear line rather than a panic or a stack trace; the program did not crash.
- A normal writable render still exits 0 and completes its progress output, so the error handling did not disturb the success path.
