## Phase C1 - PNG writer and command line

**Status:** done.
**Depends on:** none (the first phase of this plan).
**Gate level:** standard.

**Frozen contract:**

- `src/png.rs` holds `pub fn write_png(out: &mut impl Write, width: usize, height: usize, pixels: &[Colour]) -> io::Result<()>`: signature, `IHDR` (8-bit RGB, no interlace), one `IDAT` with zlib header `0x78 0x01`, stored deflate blocks of at most 65535 bytes, Adler-32 trailer over filter-prefixed scanlines, `IEND`, CRC-32 per chunk. No dependency, no real compression.
- `src/main.rs` resolves the command line once into `Settings { width, height, samples, output, format }` through `parse_args` and `resolve_format`. Defaults are 400 by 200, 16 samples, `render.png`, and the format from the output extension. An explicit `--format` wins over the extension. Unrecognized options, bad values, unrecognized formats and unrecognized extensions print `error: ...` plus the usage line to standard error and exit 2. `--width` and `--height` are at least 2, `--samples` is at least 1, and a repeated option takes the last value.
- `run` renders once and calls exactly one of `png::write_png` or `write_ppm` into an in-memory buffer, then writes the file once. An unwritable path prints `error: ...` to standard error and exits 1. Standard output carries no image bytes.
- `render(width, height, samples)` averages `samples` identical rays per pixel with no jitter, so every sample count produces the same bytes at proportional cost. The bounded materials and sampling plans consume this signature.
- `to_byte` is `pub(crate)` and shared by `write_ppm` and the PNG writer.
- `README.md` shows `cargo run --release -- --output image.png`.

**Invariants later phases depend on:**

- No dependency in `Cargo.toml`, single-threaded, no `unsafe`, deterministic bytes for the same options.
- The image goes only to the output file. Progress belongs on standard error.
- Later phases add behavior behind the one resolved `Settings` value, not a second parse.
