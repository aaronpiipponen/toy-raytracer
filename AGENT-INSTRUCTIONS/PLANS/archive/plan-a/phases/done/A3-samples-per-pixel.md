## Phase A3 - Samples per pixel (done)

**Frozen contract**

- `render` in `src/main.rs` takes `(width: usize, height: usize, samples: usize)` and returns
  `Vec<Colour>` row by row from the top.
- Each pixel sums `samples` calls to
  `ray_colour(&camera.ray(u, v), &world, &mut rng)` and pushes `colour / samples as f64` once, so the
  stored value is the average of the sampled rays.
- Sample `u` and `v` are
  `(column as f64 + rng.next_f64() - 0.5) / (width - 1) as f64` and
  `(row as f64 + rng.next_f64() - 0.5) / (height - 1) as f64`. The jitter is centred on the pixel
  centre the single-ray loop used, and neither coordinate is clamped.
- `SAMPLES: usize = 16` is the default sample count, and `main` passes it as
  `render(WIDTH, HEIGHT, SAMPLES)`.
- The render loop keeps one `Rng::new(SEED)` with `SEED = 7`. Every jitter offset and every
  scattering draw comes from that generator in draw order, so the same options produce the same
  pixel values.
- `to_byte` applies gamma 2 with `sqrt` after clamping to `0..=1`. The scene, the materials,
  `HitRecord`, `Sphere`, `Camera` and `ray_colour` keep their A1 shape.
- The sample count is a plain `usize`. No zero-sample guard, no `u`/`v` clamping, no sample
  validation and no second render path exist.
- Later phases extend this seam: the command line passes its `--samples` value as the `samples`
  argument of `render`, and the `16` default lives in `SAMPLES`.

**Verified**

- Tests in `src/main.rs`: `the_same_options_render_the_same_pixels` and
  `more_samples_change_the_pixels` are added, and `the_top_row_is_sky` calls
  `render(WIDTH, HEIGHT, SAMPLES)`. Two new test functions, one adapted, none deleted.
- `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` and
  `git diff --check` pass.
- The rendered-image gate passes at 200 by 100: the matte centre sphere, the matte ground and the
  metal sphere render as before, the outlines show graded edge pixels, and the image holds no pure
  black pixel.
