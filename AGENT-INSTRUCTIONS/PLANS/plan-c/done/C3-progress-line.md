## Phase C3 - Progress line (done)

**Status:** done.
**Depends on:** C1 (`done/C1-png-writer-and-command-line.md`).
**Gate level:** standard.

**Contract this phase fixes:**

- The render loop reports progress to the writer its caller passes. The binary passes standard
  error. The unit tests pass a sink and emit no progress.
- After each completed row the render loop writes one integer percentage of rows done. Each update
  starts with a carriage return, so the report occupies one line.
- After the last row the line ends with exactly one newline, so later output starts on its own line.
- A failed progress write ends the render with an `io::Error`. `run` propagates it, and `main` prints
  it on standard error and exits with status 1.
- The render loop adds no other output. There is no spinner, elapsed time, rate, estimate, throttle,
  terminal check, `--quiet` option, buffer, thread or explicit flush. The standard error handle is
  unbuffered, so each update reaches it immediately.
- The row order runs from the image's top row, the per-pixel sample loop is as C1 leaves it, and the
  same options write the same image bytes in both PNG and PPM.
- Progress never reaches standard output or the image file.

**Guarantees later phases rely on:**

- The render seam owns the sample count and the progress writer together. The materials plan fills
  jitter and scattering into that seam and keeps this progress contract.
- Standard output stays empty on a successful render.
- `Cargo.toml` still has no dependency, rendering stays single-threaded and no `unsafe` appears.
