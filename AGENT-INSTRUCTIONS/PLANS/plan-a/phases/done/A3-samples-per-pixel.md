## Phase A3 - Samples per pixel

**Status:** done.
**Frozen at:** `f85d9a1d0f213afecc28af7bd7e375cf3645144a`.

## Contract later phases depend on

- `render(width: usize, height: usize, samples: usize) -> Vec<Colour>` in `src/main.rs` averages
  jittered samples. One `Rng::new(SEED)` (`SEED = 7`) created in `render` before the row loop serves
  every jitter and scattering draw.
- Per pixel and per sample, the `ju` jitter draw precedes the `jv` jitter draw, and both precede the
  scattering draws of `ray_colour` for that sample. The sample ray uses the centre mapping
  `column / (width - 1)`, `row / (height - 1)` offset by `ju / (width - 1)` and
  `jv / (height - 1)`. Sample colours are summed and divided by `samples`.
- The `main` entry point calls `render(WIDTH, HEIGHT, 16)`. Command-line parsing for `--samples`
  belongs to the output plan and consumes this seam.
- `to_byte` applies gamma 2 by `(255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8`.

## Invariants preserved

- No dependency in `Cargo.toml`; standard library only.
- Rendering stays single-threaded with no `unsafe`, and reproducible from the fixed seed.
