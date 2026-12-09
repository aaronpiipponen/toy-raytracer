## Phase C3 - Progress line

**Status:** done.
**Gate level:** minimal.

Frozen decisions and guarantees later phases depend on:

- `render` writes progress through a `&mut impl Write` supplied by `run`, which passes
  `io::stderr()`. Progress output goes only to standard error. Standard output stays empty and the
  image file carries nothing but image bytes.
- The progress line reports the share of rows finished as one line that the `\r` overwrites per row,
  and it is terminated with a newline when the last row is done, so a later line or the shell prompt
  is not glued onto it. There is no percentage, timing, throttling, TTY detection or
  `--quiet`/`--verbose` option; `docs/requirements.md` item 13 asks for one line.
- A failed progress write propagates through `render`'s `io::Result` and fails loudly; it is never
  swallowed.
- Rendering is reproducible: the progress reporting adds no randomness, jitter or scene change, so
  the same options produce the same image bytes as before this line existed.
- `docs/requirements.md`, `README.md`, `Cargo.toml` and `AGENT-INSTRUCTIONS/LOCAL/gates.md` are
  unchanged; item 13 already describes the behaviour, and the stale rendered-image fallback sentence
  in `gates.md` stays a release item in the plan's `docs-pass.md`.

Left behind as regression cover: the two adapted render tests in `src/main.rs` (centre pixel, top
row) call `render` with `io::sink()` and unwrap its result; both assertions are unchanged.
