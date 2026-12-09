## Phase C1 - PNG writer and command line

**Status:** done.
**Depends on:** none (the first phase of this plan).
**Gate level:** standard.

**Frozen contract later phases depend on:**
- The binary resolves its arguments once into one `Settings` value (size, sample count, output path
  and format) before any rendering. Defaults are the requirement's: 400 by 200, 16 samples,
  `render.png`, and the format taken from the output file's extension. An explicit `--format` wins
  over the extension. Nothing else parses the command line.
- `render` takes the sample count as its third argument and averages that many identical rays per
  pixel. There is no jitter, no scattering and no new randomness, so the render stays reproducible.
- Exactly one writer runs per render: `png::write_png` for PNG and `write_ppm` for PPM. Both write
  into the same in-memory buffer, which `run` then writes to the output path once. Standard output
  carries no image bytes and no text.
- `src/png.rs` writes a valid 8-bit RGB PNG: signature, one `IDAT` of zlib stored deflate blocks,
  `IEND`, a CRC-32 per chunk, filter byte 0 per row and the Adler-32 trailer. It keeps its own CRC-32
  and Adler-32, with no crate, no build script and no real compression.
- A bad option, a bad value, an unknown format or an unknown extension prints `error: ...` and the
  usage line on standard error and exits with status 2. A write failure (unwritable path, missing
  directory) prints `error: ...` on standard error and exits with status 1. No failure falls back to
  another format or path.
- `write_ppm` and `to_byte` (now `pub(crate)`) keep serving the PPM format. `Cargo.toml` still has no
  dependency.
- `tests/cli.rs` decodes exactly this writer's PNG (chunk CRCs, one stored-block `IDAT`, filter 0).
  It is a test helper, not product code.

**Carry-overs for C3 (no extra test):**
- `src/main.rs:7` - the comment above `mod rng;` reads "Seeded randomness for the scattering and
  sampling the plans add." Rewrite it as a present-tense statement of what the module is, with no
  reference to plans or future work, in C3's edit of `src/main.rs`.
- Doc comments introduced by C1 open with a noun phrase where the style guide requires one
  imperative sentence. Rewrite the first sentence only in C3: `src/main.rs:154` `option_value`,
  `src/main.rs:192` `resolve_format`, `src/png.rs:35` `raw_scanlines`, `src/png.rs:50`
  `zlib_stream`, `src/png.rs:74` `crc32`, `src/png.rs:90` `adler32`, and `tests/cli.rs:16`
  `scratch_dir`, `tests/cli.rs:275` `crc32`, `tests/cli.rs:291` `adler32`. No code, signature or
  assertion changes.
- The stale rendered-image fallback sentence in `AGENT-INSTRUCTIONS/LOCAL/gates.md` stays untouched
  here and remains a release item in the plan's `docs-pass.md`.

**Exit:** `cargo run` writes `render.png` at 400 by 200 from the default settings, the five options
are honoured, an explicit `--format` wins over the output extension, PPM still writes through
`--format ppm` or a `.ppm` path, a bad option or value prints a usage line and exits non-zero, and
standard output carries no image bytes.
