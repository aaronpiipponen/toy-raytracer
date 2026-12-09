## Phase A3 - Samples per pixel

**Status:** done.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`) and A2
(`phases/done/A2-glass.md`).

**Frozen contract:**
- `src/main.rs` holds `const SAMPLES: usize = 16;`, the default sample count. The output plan's
  `--samples` option feeds `render`'s parameter and takes 16 as its default.
- `render` has the signature `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`.
  It creates the scene, the camera and one `Rng::new(SEED)` per call.
- Each pixel sums `ray_colour` over `samples` rays and pushes the sum divided by `samples as f64`.
  Each ray jitters its position with `u = (column as f64 + rng.next_f64()) / width as f64` and then
  `v = (row as f64 + rng.next_f64()) / height as f64`, so every sample lies inside its pixel. Both
  jitter draws and every scatter draw come from the one per-render generator, passed as `&mut Rng`.
- `main` calls `render(WIDTH, HEIGHT, SAMPLES)` and passes the pixels to `write_ppm`. Rows still run
  from `height - 1` down to `0` and the PPM output shape is unchanged.
- The sample count is a plain parameter. `render` does not validate, clamp or default it, and a
  value below 1 is not a supported input. There is no single-sample branch beside the average and no
  adaptive, stratified or low-discrepancy sampling.
- The scene, the materials, `HitRecord`, `Sphere`, `ray_colour`, `sky_colour`, `to_byte` and
  `write_ppm` are unchanged. `src/main.rs` gained no new module and `Cargo.toml` gained no
  dependency.
- `src/main.rs` `mod tests` holds three tests: `the_top_row_is_sky` renders `render(16, 8, SAMPLES)`
  and asserts the top pixel is bluer than it is red; `the_sample_count_changes_the_averaged_pixels`
  asserts `render(8, 4, 1)` differs from `render(8, 4, 2)`; `the_same_seed_renders_the_same_pixels`
  asserts two `render(8, 4, 4)` calls are equal.
- The same options give the same bytes, and the rendered image has less speckle and smoother object
  edges than the one-sample image.
- `docs/requirements.md` item 5 and `README.md` needed no wording change. No dependency, no
  `unsafe`, single-threaded rendering, and all randomness from `src/rng.rs`.
