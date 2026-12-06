## Phase C1 - PNG writer and command line

**Status:** done.
**Depends on:** none (the first phase of this plan).
**Gate level:** standard.

**Frozen contract:**
- `src/png.rs` owns the PNG writer. `write_png` takes a `&mut impl Write`, the width, the height and
  a `&[Colour]`, and writes the PNG signature, `IHDR` (8-bit truecolour RGB, no interlace), one
  `IDAT` of zlib-wrapped stored deflate blocks with a filter byte of `0` per scanline, and `IEND`.
  Each chunk carries the CRC-32 of its type and data, and the zlib trailer is the Adler-32 of the
  raw scanline data. The writer uses no crate, no table, no `unsafe` and no real compression.
- A stored deflate block carries a final flag, a 16-bit little-endian length, its one's complement,
  and at most 65535 payload bytes. The zlib header is `0x78 0x01`.
- `src/main.rs` holds `DEFAULT_WIDTH` 400, `DEFAULT_HEIGHT` 200, `DEFAULT_SAMPLES` 16,
  `DEFAULT_OUTPUT` `render.png`, `USAGE`, `Format`, `Settings`, `parse_args`, `parse_number`,
  `resolve_format`, `run` and `main`.
- The command line accepts exactly `--width`, `--height`, `--samples`, `--output` and `--format`.
  `--width` and `--height` require at least 2, `--samples` requires at least 1, and a repeated
  option keeps its last value. A missing value, an unknown option, a positional argument, an
  unparsable number, an out-of-range number and an unrecognised format are all rejected.
- An explicit `--format` wins over the output extension. Without one, a `.png` extension selects
  PNG and a `.ppm` extension selects PPM; any other extension, including none, is rejected. The
  defaults therefore produce `render.png` as PNG.
- `main` collects the arguments, resolves them once and prints `error: <message>` followed by
  `USAGE` to standard error for a bad command line, then exits with status 2. A render or write
  error prints `error: <message>` to standard error and exits with status 1. `main` returns `()`.
- `run` renders once, builds the whole image in a `Vec<u8>` and writes it with one `fs::write` call.
  PNG goes through `png::write_png`, PPM through the existing `write_ppm`. No image byte reaches
  standard output, and no second output path exists.
- `render(width, height, samples)` averages `samples` evaluations of one unjittered ray per pixel.
  Every sample count produces the same pixels, so the same options produce the same bytes.
- `to_byte` is `pub(crate)`, so `src/png.rs` uses the same channel conversion as `write_ppm`.
- `README.md` shows `cargo run --release -- --output image.png`. `docs/requirements.md` and
  `AGENT-INSTRUCTIONS/LOCAL/gates.md` are unchanged.

**Decisions later phases rely on:**
- One resolved `Settings` value drives one render and exactly one writer. Later phases add
  behaviour behind that value rather than a second parse.
- Standard output stays clean on a successful run, so the progress line belongs on standard error.
- `render` is the seam that later phases extend with sampling and scattering. It takes the sample
  count here and applies no jitter.

**Verification that proved it:** `cargo build`, `cargo test` (5 unit and 3 integration tests),
`cargo clippy -- -D warnings`, `cargo fmt --check` and `git diff --check` passed on
`e180476..32938e6`. The rendered image gate at 80 by 40 and 4 samples opened as a valid PNG showing
the sphere and the sky, PPM still wrote P3 text, the default run wrote a 400 by 200 `render.png`
with nothing on standard output, and a `.jpg` output exited 2 with the usage line and no file.
Three test functions were added, two changed and none deleted.

**Carry-over into C3:** none.
