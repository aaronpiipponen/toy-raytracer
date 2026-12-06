## Phase C1 - PNG writer and command line (done)

**Status:** done.
**Depends on:** none.
**Gate level:** standard.

**Contract this phase fixes:**

- The binary writes the image to the one file named by `--output`. No image bytes reach standard
  output on any path.
- The command line accepts exactly `--width`, `--height`, `--samples`, `--output` and
  `--format png|ppm`, each option followed by its value. A repeated option keeps its last value.
  No other option, flag or positional argument exists.
- An explicit `--format` wins over the output file's extension. With no explicit format the
  extension decides: `.png` writes PNG and `.ppm` writes PPM. A missing extension and every other
  extension are bad values, so the program never guesses a format.
- These all print `error: ...` and the usage line on standard error and exit with status 2, before
  any rendering and before any file is created: a missing value, an unknown option, a positional
  argument, an unparsable number, a width or height below 2, a sample count below 1, an
  unrecognised format and an unrecognised output extension.
- An unwritable output path fails loudly: `error: ...` on standard error and exit status 1. The
  error is never swallowed and no fallback path or format is used.
- A width or height of at least 2 is required because the camera maps pixel centres with
  `width - 1` and `height - 1`.
- The render seam takes the requested size and the sample count, and each pixel averages that many
  rays. The rays are identical because there is no jitter, so the sample count changes the cost and
  not the pixels.
- The PNG writer lives in `src/png.rs`: PNG signature, `IHDR` for 8-bit truecolour RGB with no
  interlace, one `IDAT` holding a zlib stream of stored deflate blocks of at most 65535 bytes,
  `IEND`, a CRC-32 per chunk, filter byte 0 per scanline and an Adler-32 trailer. It uses the
  standard library only and contains no compression and no decoder.
- The PPM writer stays `write_ppm` in `src/main.rs` and stays reachable through `--format ppm` or a
  `.ppm` output path. There is no third output path.
- Rendering is reproducible: the same options give the same file bytes.

**Guarantees later phases rely on:**

- One settings value is resolved once from the command line before rendering. Later phases add
  behaviour behind it and never add a second parse.
- The render seam owns the size and the sample count. The materials plan fills jitter and
  scattering into the same seam.
- `Cargo.toml` still has no dependency, rendering stays single-threaded and no `unsafe` appears.
- The rendered-image command in `AGENT-INSTRUCTIONS/LOCAL/gates.md` runs as written. Its stale
  fallback sentence stays a release item in `docs-pass.md` and is not a phase edit.
