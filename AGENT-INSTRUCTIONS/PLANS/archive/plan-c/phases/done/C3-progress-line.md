## Phase C3 - Progress line

**Status:** done.
**Depends on:** C1 (`phases/done/C1-png-writer-and-command-line.md`).
**Gate level:** minimal.

**Frozen contract:**

- `render(width, height, samples)` in `src/main.rs` reports rows done on standard error after each row: a carriage return overwrites one line showing `{done}/{height} rows`, with `done` running from 1 to `height`, and the stream flushed per row. After the row loop, a terminating newline ends the final `height/height rows` line.
- Progress goes only to standard error. Standard output carries nothing, and the image file carries no progress bytes. Image bytes for identical options are unchanged.
- A failed flush of standard error does not fail the render. Progress is advisory and retained nowhere.
- No progress option, timing or throttling exists. The signature, scene, sampling and output writers are unchanged from C1.

**Invariants later phases depend on:**

- No dependency in `Cargo.toml`, single-threaded, no `unsafe`, deterministic bytes for the same options.
- The image goes only to the output file. Progress belongs on standard error.
