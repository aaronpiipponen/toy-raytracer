## Phase C1 - PNG writer and command line

**Status:** done.
**Depends on:** none (starting tree at `e180476`).

**Frozen contract:**
- The command line takes `--width`, `--height`, `--samples`, `--output <path>` and
  `--format png|ppm`. The defaults are 400 by 200, 16 samples and `render.png`. A repeated option's
  last value wins.
- An explicit `--format` wins over the output extension. A `.png` extension selects PNG and a `.ppm`
  extension selects PPM. An unknown option, an unparsable or out-of-range value, an unknown format,
  or an output extension that is neither `png` nor `ppm` prints `error: ...` and the usage line on
  standard error and exits with status 2.
- Width and height are at least 2 and samples is at least 1.
- `Settings` carries the resolved width, height, samples, output path and format. The command line
  resolves into it once before rendering, and `run(&Settings)` is the only render entry.
- `run` renders once, builds the image bytes in memory, and writes them once with `fs::write` to the
  output path. An unwritable path prints `error: ...` on standard error and exits with status 1.
  Standard output carries no image bytes.
- `render(width, height, samples)` averages `samples` identical rays per pixel with no jitter, so the
  same options give the same bytes.
- `to_byte(channel: f64) -> u8` is `pub(crate)` and clamps to 0..=1 before scaling to 0..=255.
- `src/png.rs` exposes
  `pub fn write_png(out: &mut impl Write, width: usize, height: usize, pixels: &[Colour]) -> io::Result<()>`.
  It writes an 8-bit RGB, non-interlaced PNG: the signature, one `IHDR`, one `IDAT` holding a zlib
  stream of stored deflate blocks of at most 65535 bytes plus the Adler-32 trailer, and `IEND`.
  Chunk CRC-32, block framing and Adler-32 are private functions in the module. No dependency, no
  build script and no real compression.
- `write_ppm` keeps its exact signature in `src/main.rs` and is reached only through `--format ppm`
  or a `.ppm` output path.
- `Cargo.toml` keeps no dependency, rendering stays single-threaded with no `unsafe`, and the change
  adds no randomness.
- `tests/cli.rs` covers the three public behaviours through the built binary: a PNG whose pixels
  match the PPM render, rejection of an unknown option and a bad value with a non-zero exit, and
  extension-derived format with explicit `--format` winning. Its helpers provide a scratch directory,
  a binary runner, a PNG decoder and a P3 reader.
- `README.md` shows `cargo run --release -- --output image.png` and `cargo test`. `docs/requirements.md`,
  `Cargo.toml` and `AGENT-INSTRUCTIONS/LOCAL/gates.md` are unchanged. The stale rendered-image
  fallback sentence in `gates.md` remains a release item in `docs-pass.md`.
