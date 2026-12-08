## Phase C3r - Progress line [DONE]

Implemented and verified at head `8b6c026`. Build instructions retired. Later phases consume these
frozen contracts:

- `render(width: usize, height: usize, samples: usize) -> Vec<Colour>` in `src/main.rs` keeps its
  signature and now reports progress. After each finished row it writes `\r{percent}%` to standard
  error, where `percent` is `(height - row) * 100 / height`, and it writes one newline after the last
  row. Standard output stays empty. The pixel bytes are identical to revision `398b7a3` for the same
  options (16 by 8 PPM SHA-256 `a71cecd2…b56c5`).
- `render`'s doc comment states the progress side effect. It is the only doc text added there.
- The doc comments of `src/png.rs`'s `scanline_data`, `crc32` and `adler32` open with an imperative
  sentence.
- `to_byte` carries a doc comment stating clamping and scaling only, with no gamma and no square
  root, because that is the function on this branch. The release merge resolves the gamma-2 wording
  with the materials plan, as `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-c-C3.md` records.
- `tests/cli.rs`'s `writes_a_png_whose_pixels_match_the_ppm_render` additionally asserts an empty
  standard output, a non-empty standard error, a carriage return in it, and a final newline. No test
  function was added or deleted; the phase added zero and changed one. No test asserts progress
  wording or cadence.

**Held invariants:** no dependency in `Cargo.toml`, single-threaded rendering, no `unsafe`, no new
option, configuration key or retained record, and the same options produce the same bytes.

**Scope delivery:** this phase delivered the scoped C3 work against the settled render seam, so the
`C3` row is `not applicable`.

**Carry-overs:** none.
