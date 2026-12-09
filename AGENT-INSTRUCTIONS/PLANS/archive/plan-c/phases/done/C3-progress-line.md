## Phase C3 - Progress line

**Status:** done.
**Depends on:** C1.

**Frozen contract later phases depend on:**
- `render(width, height, samples)` reports the share of finished rows on standard error from inside
  its row loop. After each row it writes one integer percentage in the form `\r{percent:3}%`, so the
  line is overwritten in place, and after the last row it writes one newline. The last row prints
  `100%`. The percentage is `(rows_done + 1) * 100 / height`, with integer division.
- The progress line is the only output of a successful render. Standard output stays empty, and no
  progress byte enters the image file or any writer. A render failure reports `error: ...` on
  standard error on its own line after the terminated progress line.
- The progress line changes no image byte. The render loop still averages the same `samples` identical
  rays per pixel, and the draw order, pixels, sampling, scene, camera, format selection and output path
  keep the values the settings resolve.
- Rendering stays single-threaded and reproducible. There is no progress option, throttle, elapsed
  time, callback, colour, bar, new state or stored record.
- `render`'s signature, `run`, `main`, the settings, the command line, `write_ppm` and
  `png::write_png` hold their C1 shapes.
- Every doc comment in `src/main.rs`, `src/png.rs` and `tests/cli.rs` opens with one imperative
  sentence, the `render` doc comment names the standard-error report as a side effect, and the
  `mod rng;` comment states what the module is in the present tense with no plan reference.
- No test function was added or removed. The two render tests in `src/main.rs` and the three tests in
  `tests/cli.rs` keep their bodies and assertions, and no test asserts the progress text or its
  cadence.
**Exit:** a render shows its row share on standard error while it runs, the finished line is
terminated, standard output stays empty, and the image bytes for identical options are unchanged.
