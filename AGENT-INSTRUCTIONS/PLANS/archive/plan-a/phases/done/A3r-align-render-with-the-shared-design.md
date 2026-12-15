## Phase A3r - Align render with the shared design

**Status:** done.
**Frozen at:** `f85d9a1d0f213afecc28af7bd7e375cf3645144a`.

## Contract later phases depend on

- `render(width: usize, height: usize, samples: usize) -> Vec<Colour>` in `src/main.rs` is the
  render seam. One `Rng::new(SEED)` (`SEED = 7`) created in `render` before the row loop serves
  every jitter and scattering draw of the render.
- Draw order is pinned: rows top to bottom, columns left to right. Per pixel and per sample, the
  `ju` jitter draw precedes the `jv` jitter draw, and both precede the scattering draws of
  `ray_colour` for that sample. The sample ray uses the centre mapping
  `column / (width - 1)`, `row / (height - 1)` offset by `ju / (width - 1)` and
  `jv / (height - 1)`.
- Each pixel averages its `samples` ray colours: the sample colours are summed and divided by
  `samples`. The branch entry point `main` calls `render(WIDTH, HEIGHT, 16)`.
- `to_byte` applies gamma 2 by `(255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8`. `write_ppm`
  calls `to_byte` three times per pixel.

## Invariants preserved

- No dependency in `Cargo.toml`; standard library only.
- Rendering stays single-threaded with no `unsafe`, and reproducible from the fixed seed.
