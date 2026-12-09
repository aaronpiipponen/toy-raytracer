## Phase C3 - Progress line

**Status:** done.
**Depends on:** C1 (the render loop and resolved settings it leaves).

**Frozen contract:**
- `render` takes a progress writer and returns a fallible result:
  `fn render(width: usize, height: usize, samples: usize, progress: &mut impl Write) -> io::Result<Vec<Colour>>`.
  It still averages `samples` rays per pixel with no jitter, and the pixels are unchanged for the
  same options.
- After each completed row, `render` writes `\rrendering: <done>/<height> rows` to `progress` and
  flushes it. After the last row it writes a final newline. A failed write or flush propagates
  through the returned `io::Result`.
- `run` passes `io::stderr()` to `render` and propagates the result, so a failed progress write
  reaches `main`'s existing `error: {error}` branch and exit status 1.
- Progress goes only to standard error. Standard output stays empty and the image file carries only
  image bytes.
- There is no progress option, throttle, timer or percentage formatting, and no separate progress
  type.
- The two render tests pass `std::io::sink()` as the progress writer and keep their pixel
  assertions.
- `docs/requirements.md`, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md` and `Cargo.toml` are
  unchanged.
