## Phase A3 - Samples per pixel

**Status:** done.
**Frozen contract for later phases and the release.** Current source owns the exact signatures, scene values and line numbers.

### Sampling loop
- `render(width: usize, height: usize, samples: usize) -> Vec<Colour>` builds the scene, the camera and one `Rng::new(SEED)` before the pixel loops.
- Every pixel is the mean of `samples` rays. Each ray's `u` is `(column as f64 + rng.next_f64()) / width as f64` and its `v` is `(row as f64 + rng.next_f64()) / height as f64`, so every sample lies inside its pixel, and the accumulation divides by `samples as f64`.
- Every sample and every pixel draw from the single generator, in raster order. The same options produce identical pixels (requirement 6).
- `render` applies no clamp or validation to `samples`; its doc comment states that a sample count of zero is invalid.
- `const SAMPLES: usize = 16;` in `src/main.rs` is the program's sample count, passed by `main`. `ray_colour`, `sky_colour`, `to_byte`, `write_ppm`, the scene, the camera and the materials are unchanged, and gamma 2 stays applied once in `to_byte`.

### Tests
- `src/main.rs` `the_top_row_is_sky` renders `8, 4, SAMPLES` with its assertion and message.
- `the_same_options_render_identical_pixels` asserts that two renders with the same options are equal.
- `the_sample_count_changes_the_pixels` asserts that a one-sample render differs from a sixteen-sample render.

### Docs and release consequences
- `docs/requirements.md` item 5 states the jittered sample average with default 16. `README.md` does not describe sampling.
- The output plan's command line passes its `--samples` value to this `render` parameter; the program default stays 16.
