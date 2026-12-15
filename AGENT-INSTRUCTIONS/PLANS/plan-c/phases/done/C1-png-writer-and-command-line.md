## Phase C1 - PNG writer and command line (done)

**Status:** done. Frozen contract from this phase; current source (`src/main.rs`,
`src/png.rs`, `tests/cli.rs`) owns the exact signatures and values.

- The binary resolves one settings value from `--width`, `--height`, `--samples`,
  `--output` and `--format` before rendering. Defaults are 400 by 200, 16 samples and
  `render.png`. An explicit `--format` wins over the output extension; without one, the
  extension selects PNG or PPM and any other or missing extension is an error.
- An unknown option, a missing or unparsable value, an out-of-range value, or an
  unrecognised format prints a usage line on standard error and exits non-zero before any
  file is written. Width and height are at least 2 and samples at least 1.
- `render` takes the sample count and averages that many identical rays per pixel. There is
  no jitter, scattering, gamma or randomness in this seam; the sample count is a parameter
  the materials plan consumes.
- The image is written only to the chosen output path, as PNG through `src/png.rs`
  (dependency-free stored deflate blocks, CRC-32 per chunk, Adler-32 trailer) or as PPM
  through the existing `write_ppm`. Exactly one writer runs per render. Standard output
  carries no image bytes.
- The same options give the same bytes. No dependency was added to `Cargo.toml`.
- Later phases add behaviour behind the one resolved settings value, not a second parse.
