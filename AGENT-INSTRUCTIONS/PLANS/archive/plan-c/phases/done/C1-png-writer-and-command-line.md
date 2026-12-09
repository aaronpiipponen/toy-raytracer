## Phase C1 - PNG writer and command line

**Status:** done.
**Gate level:** standard.

Frozen decisions and guarantees later phases depend on:

- One resolved settings value owns width, height, samples, output path and format, and it is built
  once before any rendering. Defaults and option parsing live only in `src/main.rs`; later phases read
  them there instead of copying values.
- An explicit `--format` wins over the output file's extension; otherwise the extension decides, and
  an unrecognised one is an error rather than a guessed format.
- Invalid input prints an error plus the usage line on standard error and exits with status 2; a
  failed file write reports on standard error and exits with status 1. Standard output carries no
  image bytes and no other text.
- `main` resolves the options once, `run` renders once and writes exactly one file. There is no
  second output path and no stdout image path.
- `render` is the only scene render and the seam later phases consume: each pixel averages the
  requested number of identical, unjittered rays. The same options give the same bytes.
- The PNG writer is `src/png.rs`: dependency-free, one `IHDR`, one `IDAT` of zlib stored blocks,
  correct CRC-32 per chunk and Adler-32 trailer, and filter byte 0 per scanline. `write_ppm` remains
  the only PPM path and is reachable through `--format ppm` or a `.ppm` output path.
- `to_byte` is shared by both writers and converts a channel to a byte.
- `README.md` shows the real command line; `docs/requirements.md` is unchanged because items 11 and
  12 already describe this behaviour.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` was not edited. Its stale rendered-image fallback sentence
  stays a release item in the plan's `docs-pass.md`.

Left behind as regression cover: the two adapted render tests in `src/main.rs` (centre pixel, top
row) and the three binary-level tests in `tests/cli.rs` (PNG pixels match PPM, rejected input,
format selection).
