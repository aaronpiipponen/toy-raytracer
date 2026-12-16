## Phase C3 - Progress line (done)

**Status:** done. Frozen contract from this phase; current source (`src/main.rs`) owns the
exact code.

- While rendering, `render` reports on standard error one carriage-return-prefixed
  `<done> / <height> rows` text per finished row, flushed before the next row starts.
- The finished progress line ends with a newline.
- Standard output carries no progress text and no progress byte reaches the image file.
- Image bytes for identical options are identical with and without the progress line.
  The `render` signature, the scene, sampling and the output formats are unchanged.
