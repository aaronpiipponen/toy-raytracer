## Phase A3 - Samples per pixel

**Status:** done.
**Gate level:** standard.

**Frozen contract (later phases rely on this; current source owns the exact signatures):**
- `src/main.rs` holds `const SAMPLES: usize = 16;`.
- `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` creates one `Rng::new(SEED)` per render. For every pixel it averages `samples` rays whose `u` and `v` are jittered inside that pixel by `Rng::next_f64`, then divides the summed colour by `samples`.
- The jitter and the material scatterings draw from the same generator stream, so one seed fixes the whole image.
- `main` calls `render(WIDTH, HEIGHT, SAMPLES)`. The PPM output and gamma 2 in `to_byte` are unchanged.
- No command-line option, zero-sample guard, adaptive sampling or second generator exists. The output plan's command line passes its parsed `--samples` value to `render`.
- Tests in `src/main.rs`: `the_top_row_is_sky` renders a 20 by 10 image with `SAMPLES`; `a_render_with_samples_repeats_itself_for_the_same_seed` renders a 16 by 8 image with four samples twice and compares the results.
- Known carry-over: none.

**Invariants:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded rendering.
- All randomness comes from the one seeded generator in `src/rng.rs`; the same render options produce the same bytes.
- Rendering tests check a few pixels of a small image, never a whole image.
