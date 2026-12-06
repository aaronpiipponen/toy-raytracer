## Phase A3 - Samples per pixel [DONE]

Frozen contracts later phases depend on:

- `src/main.rs` owns `const SAMPLES: usize = 16;` and
  `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`. A pixel's colour is the
  mean of `samples` `ray_colour` results.
- Each sample offset is `(column as f64 + rng.next_f64()) / (width - 1) as f64`, and the same for
  `v`. One `Rng::new(SEED)` created inside `render` drives every jitter and every material scatter,
  so the same options give the same pixels. The offset formula is settled as written; on the last
  column it can slightly exceed 1, which is accepted, not a defect.
- `main` calls `render(WIDTH, HEIGHT, SAMPLES)`. `WIDTH`, `HEIGHT`, `SEED`, `MAX_BOUNCES` and the
  PPM output stay fixed until the output plan adds the command line; that plan feeds `--samples`
  into the `samples` argument and `SAMPLES` remains its default.
- `ray_colour`, `to_byte` (gamma 2), the camera, the four-sphere scene, the materials, `Cargo.toml`
  and the output format are unchanged. No dependency, no `unsafe`, no second RNG stream.
- `src/main.rs` tests: `the_top_row_is_sky` renders `render(8, 4, SAMPLES)` with the same sky
  assertion; `the_same_options_render_the_same_pixels` asserts equal pixels for equal options;
  `more_samples_reduce_the_noise_between_neighbouring_pixels` asserts that 16 samples sum less
  neighbour colour distance than one sample on a 16 by 8 image.
- `docs/requirements.md` item 5 already states the sampling contract and `README.md` still describes
  the one fixed scene; both were re-read with no edit.
