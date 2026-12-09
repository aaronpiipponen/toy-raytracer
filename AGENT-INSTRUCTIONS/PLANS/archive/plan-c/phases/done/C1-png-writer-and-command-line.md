## Phase C1 - PNG writer and command line (done)

**Status:** done.
**Gate level:** standard.

**Outcome:** the binary resolves `--width`, `--height`, `--samples`, `--output <path>` and
`--format png|ppm` once into one settings value before rendering, writes the image only to the
named file, and prints nothing on standard output. With no arguments it renders 400 by 200 at 16
samples to `render.png`.

**Frozen contract for later phases:**
- `src/png.rs` holds the dependency-free writer: one `IDAT` chunk of zlib stored deflate blocks,
  CRC-32 per chunk and an Adler-32 trailer. Nothing imports a crate or uses `unsafe`.
- The format choice resolves as: an explicit `--format` wins; otherwise the output extension
  selects `png` or `ppm`; any other extension without an explicit format is a bad value.
- Bad option, unparsable value, out-of-range size or sample count, unrecognised format and
  unrecognised extension each print the usage line on standard error and exit with status 2. A
  render or write failure prints on standard error and exits with status 1. No failure writes an
  image.
- `write_ppm` in `src/main.rs` remains the single PPM path, reachable through `--format ppm` or a
  `.ppm` output path.
- `render(width, height, samples)` averages `samples` identical rays per pixel with no jitter, so
  every sample count produces the same bytes at proportional cost. It is the seam the materials
  plan fills in.
- `to_byte` is `pub(crate)` in `src/main.rs`, shared by both writers.
- The image stays reproducible: the same options produce the same bytes.
- `README.md` shows the real command line. The rendered-image fallback sentence in
  `AGENT-INSTRUCTIONS/LOCAL/gates.md` is a release item recorded in the plan's `docs-pass.md`.

**Later phases inherit:** `render` is called once from `run` with the resolved resolution and sample
count. A phase that changes rendering must call `render` there, not add a second render path.
