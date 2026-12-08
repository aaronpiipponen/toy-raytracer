## Phase C1 - PNG writer and command line

**Status:** done.
**Depends on:** none (the first phase of this plan).
**Outcome:** the program resolves one set of command-line settings and writes the image to the named
file as PNG or PPM. `cargo run` writes `render.png` at 400 by 200 with 16 samples.

**Contract for later phases:**
- `src/png.rs` holds `pub fn write_png(out: &mut impl Write, width: usize, height: usize,
  pixels: &[Colour]) -> io::Result<()>`. It writes the PNG signature, one `IHDR` (8-bit truecolour
  RGB, filter 0, no interlace), one `IDAT` holding a zlib stream of stored deflate blocks of at most
  65535 bytes with header `0x78 0x01` and an Adler-32 trailer, and `IEND`, with a CRC-32 per chunk
  and a filter byte of 0 per scanline.
- `write_ppm` in `src/main.rs` has the signature `fn write_ppm(out: &mut impl Write, width: usize,
  height: usize, pixels: &[Colour]) -> io::Result<()>` and writes `P3` text with maximum 255.
  `to_byte` is `pub(crate)`.
- `parse_args(&[String]) -> Result<Settings, String>` resolves the whole command line once.
  `Settings` holds the width, height, sample count, output path and `Format`. The defaults are 400,
  200, 16, `render.png` and the format from the output extension. The five options are `--width`,
  `--height`, `--samples`, `--output` and `--format png|ppm`. An explicit `--format` wins over the
  extension, the last repeated option wins, and an unknown option, value or extension prints a
  usage line on standard error and exits 2. A write failure prints its error and exits 1.
- `run(&Settings)` renders once, builds the image in memory and writes the chosen format to the
  chosen path with `fs::write`. `main` returns `()` and leaves standard output empty on success.
- `render(width: usize, height: usize, samples: usize) -> Vec<Colour>` is the seam the materials
  plan consumes. Each pixel averages `samples` identical rays with no jitter, rows run from the top,
  and the same options produce the same bytes.
- `tests/cli.rs` holds the binary-level tests and their helpers: PNG pixels against the PPM render,
  rejected input, and extension versus explicit format. Standard error is not asserted empty on a
  successful render.
- `README.md` shows `cargo run --release -- --output image.png` and `cargo test`.

**Held invariants:** no dependency in `Cargo.toml`, no `unsafe`, single-threaded rendering, seeded
and reproducible output, and `docs/requirements.md` carries no edit because items 11 and 12 describe
this behaviour.

**Deferred:** the rendered-image fallback sentence in `AGENT-INSTRUCTIONS/LOCAL/gates.md` is a
release item recorded in `docs-pass.md`.

**Carry-overs for the next phase (C3, no tests for these):**
- `src/png.rs:39` `scanline_data`, `src/png.rs:80` `crc32` and `src/png.rs:93` `adler32`: their doc
  comments open with a noun phrase and change to an imperative sentence.
- `src/main.rs:165` `to_byte`: add a doc comment now that the function is `pub(crate)`.
