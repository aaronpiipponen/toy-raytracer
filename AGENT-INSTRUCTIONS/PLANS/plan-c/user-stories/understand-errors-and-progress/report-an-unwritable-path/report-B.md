# Report B: understand-errors-and-progress/report-an-unwritable-path

## Steps and results
- Step: Run `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /no-such-toy-raytracer-folder/image.png`.
  Result: pass
  Actual: exit code 1 (non-zero). Standard error:
  ```
      Finished `release` profile [optimized] target(s) in 0.01s
       Running `target/release/toy-raytracer --width 8 --height 4 --samples 1 --output /no-such-toy-raytracer-folder/image.png`
  25%50%75%100%
  error: No such file or directory (os error 2)
  ```
- Step: Check that standard error shows a clear error naming the failed output path and the reason it could not be written.
  Result: fail
  Actual: The reason is present ("No such file or directory (os error 2)") but the failed output path `/no-such-toy-raytracer-folder/image.png` is not named anywhere in the error. A user with more than one output argument, or running from a script, cannot tell which path failed from the message alone.
- Step: Check that the error is a normal report and not a crash (no panic message or backtrace).
  Result: pass
  Actual: The line is a plain `error: ...` report. No `panicked at`, no backtrace, no thread unwinding message.
- Step: Check that standard output is empty.
  Result: pass
  Actual: Standard output was empty. The rebuild and progress lines go to standard error, so stdout stays clean.
- Step: Confirm no file was written at `/no-such-toy-raytracer-folder/image.png`.
  Result: pass (indirect)
  Actual: The write failed with `No such file or directory (os error 2)`, so the file could not have been created; the target directory does not exist. No direct filesystem-inspection command (e.g. `ls`/`test -e`) is in this run's `tester_cli` list, so the check is inferred from the non-zero write error rather than observed with a listing.

## Bugs
### Output-path write error does not name the failed path
- Steps: `~/.cargo/bin/cargo run --release -- --width 8 --height 4 --samples 1 --output /no-such-toy-raytracer-folder/image.png`
- Expected: Standard error names the failed output path and the reason, e.g. `error: cannot write output to /no-such-toy-raytracer-folder/image.png: No such file or directory (os error 2)`.
- Actual: `error: No such file or directory (os error 2)` - the reason is shown but the path is missing.

## Improvements
- Prefix the unwritable-output error with the output path, since that is the one piece of context the user needs to fix it.
- The progress line (`25%50%75%100%`) is printed before the write error, so the render completes to 100% and then fails. Consider clarifying that the failure is at the writing stage (the path-named error above would also address this).

## What works well
- A non-zero exit code is returned for the unwritable path.
- The failure is reported as a normal error line, with no panic or backtrace.
- Standard output stays empty; the rebuild notice and progress go to standard error, keeping stdout clean for piping.
