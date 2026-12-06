## Phase C1 - PNG writer and command line

**Status:** done.
**Gate level:** standard.
**Frozen at:** commit `55517b0` on branch `plan-c` (base `e180476`).

**Frozen contract:**
- `src/png.rs` holds `pub fn write_png(out: &mut impl Write, width: usize, height: usize, pixels: &[Colour]) -> io::Result<()>`. It writes the PNG signature, one `IHDR` (8-bit truecolour RGB, no interlace), one `IDAT` of zlib-wrapped stored deflate blocks of at most 65535 bytes, and `IEND`. Each scanline starts with filter byte `0`. Chunk CRC-32 and the zlib Adler-32 are computed inside the module. `pixels` is row-major from the top and holds exactly `width * height` colours, which the caller guarantees.
- `src/main.rs` holds the constants `DEFAULT_WIDTH` 400, `DEFAULT_HEIGHT` 200, `DEFAULT_SAMPLES` 16 and `DEFAULT_OUTPUT` `render.png`, the `Format` enum, `Settings { width, height, samples, output, format }`, and `USAGE`.
- `parse_args(args: &[String]) -> Result<Settings, String>` accepts exactly `--width`, `--height`, `--samples`, `--output` and `--format png|ppm`, each taking the next argument. A repeated option keeps its last value. Width and height must be at least 2, samples at least 1, and any other option, missing value or unparsable value is an error. `--output` accepts any path string. An explicit `--format` wins over the extension. Without one, a `.png` extension selects PNG, a `.ppm` extension selects PPM, and every other or missing extension is an error.
- `resolve_format(explicit: Option<Format>, output: &Path) -> Result<Format, String>` owns the format precedence and extension rule above.
- `run(settings: &Settings) -> io::Result<()>` is the only writer: it renders once, builds the image in a `Vec<u8>` through `png::write_png` or `write_ppm`, and writes the bytes with one `fs::write`. `write_ppm(out, width, height, pixels) -> io::Result<()>` keeps its signature and P3 output.
- `main` exits with status 2 after printing `error: {message}` and `USAGE` to standard error for a bad command line, and exits with status 1 after printing `error: {error}` for a failed write. A successful render writes nothing to standard output and nothing to standard error.
- `render(width: usize, height: usize, samples: usize) -> Vec<Colour>` builds the scene and camera and returns every pixel row by row from the top. Each pixel averages one unjittered ray over `samples` iterations, so every sample count produces the same bytes. The function performs no I/O.
- `to_byte(channel: f64) -> u8` is `pub(crate)` and clamps to 0..=1 before scaling by 255.999.
- `render`'s doc comment states the sample average and the missing jitter.
- `tests/cli.rs` holds three binary-level tests: `writes_a_png_whose_pixels_match_the_ppm_render` (decodes the stored-block PNG, verifies signature, chunk CRCs, `IHDR`, zlib header, stored-block framing, Adler-32 and filter bytes, and compares four pixels with the PPM render), `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit`, and `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win`. The decoder and P3 reader are test helpers, not product code.
- Test budget: 3 test functions added, 2 adapted in `src/main.rs`, 0 deleted.
- `README.md` shows `cargo run --release -- --output image.png`. `docs/requirements.md` is unchanged. `AGENT-INSTRUCTIONS/LOCAL/gates.md` is unchanged. Its rendered-image fallback sentence is on the plan's `docs-pass.md` list for the release.

**Carry-over for C3:** `render` emits no progress output. The progress line is added to standard error during the render, and the image bytes for identical options stay exactly the bytes this phase produces.
