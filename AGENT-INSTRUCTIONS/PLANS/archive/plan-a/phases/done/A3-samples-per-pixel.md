## Phase A3 - Samples per pixel (done)

**Status:** done. Frozen contract only; current source owns signatures and values.

- `render` in `src/main.rs` takes a sample count and `main` passes the constant `SAMPLES_PER_PIXEL`,
  16. Callers pass a count of at least 1; `render` does not validate it.
- Each pixel averages that many rays jittered inside its pixel cell, in row-descending,
  column-ascending, sample order, with the `u` draw, then the `v` draw, then the scatter draws.
- Jitter and scatter draw from the one seeded generator `render` creates, so the same options give
  the same bytes.
- Averaging happens on linear colours inside `render`; gamma 2 stays at write time in `to_byte`.
- No command-line option reads the sample count yet.
