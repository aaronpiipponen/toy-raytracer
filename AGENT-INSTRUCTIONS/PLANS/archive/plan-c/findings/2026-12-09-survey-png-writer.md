# Survey - PNG writer and its wiring (2026-12-09)

Read-only `ops-scout` area return for plan-c's closing survey.

## Verdict

Correct against `docs/requirements.md` item 11 and the plan's binding design rules. No defect.

## Evidence

- `src/png.rs:15` - PNG signature `89 50 4E 47 0D 0A 1A 0A`, exact.
- `src/png.rs:17-21` - IHDR: width/height big-endian, then `[8, 2, 0, 0, 0]` = bit depth 8, colour
  type 2 (RGB), compression 0, filter 0, interlace 0. Length 13.
- `src/png.rs:25` - zlib header `[0x78, 0x01]` (`0x7801 = 30721 = 31*991`, valid FCHECK).
- `src/png.rs:26-33` - `chunks(65535)` so payload <= 65535; header byte `0x01` final / `0x00`
  non-final (BTYPE 00 stored); `length.to_le_bytes()` and `(!length).to_le_bytes()` little-endian
  NLEN.
- `src/png.rs:34` - Adler-32 over the raw scanline data, appended big-endian.
- `src/png.rs:55-63` - `write_chunk` writes length big-endian, type, data, then CRC-32 over
  `kind + data` big-endian.
- `src/png.rs:66-79` - standard reflected CRC-32, init/xorout `0xFFFF_FFFF`, polynomial `0xEDB8_8320`.
- `src/png.rs:82-90` - Adler-32 init a=1, b=0, modulus 65521, returns `(b<<16)|a`.
- `src/png.rs:41-51` - `raw_scanlines` pushes filter byte 0, then `to_byte` of x/y/z per pixel,
  row-major.
- `src/main.rs:72-82` - `render` iterates rows top-first; `src/camera.rs:30-35` maps `v` from the
  lower left, so array row 0 is the top row. `src/png.rs:43-45` writes array row 0 first, so the PNG
  order matches.
- `tests/cli.rs:165-260` - independent `decode_png` re-derives signature, IHDR fields, per-chunk CRC,
  one-IDAT count, zlib header, stored-block framing, Adler over raw, per-row filter 0, raw length.
- `tests/cli.rs:40-78` - compares PNG pixels with the PPM render at first, centre and last index.
- `src/main.rs:203-204` - one call each to `png::write_png` and `write_ppm`; `write_ppm` defined at
  `src/main.rs:96-113` and reached via `Format::Ppm`. No third output path.
- `Cargo.toml:6` - `[dependencies]` empty; no `unsafe` in `src/`; no compression beyond stored blocks.
- `src/png.rs:5,46-48` and `src/main.rs:92` - one `to_byte`, shared by both writers.

## Out-of-scope observations

- `src/main.rs:7-9` `#[allow(dead_code)] mod rng;` and `src/vec3.rs:21-23`
  `#[allow(dead_code)] pub fn cross` are pre-existing plumbing for the materials/geometry plans,
  not plan-c.
- No gamma or jitter in `to_byte`/render; requirement 5 owns that.
