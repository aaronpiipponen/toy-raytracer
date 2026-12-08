## Phase A3 - Samples per pixel

**Status:** done.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`, commit `10dca72`) and A2 (`phases/done/A2-glass.md`, tested head `ec4c5d1`).
**Gate level:** standard.

**Contract:**
- `src/main.rs` adds `const SAMPLES: usize = 16;` directly after `const HEIGHT: usize = 100;`. `WIDTH`, `HEIGHT`, `SEED` and `MAX_BOUNCES` keep their values.
- `render` is `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`. It creates `scene()`, `Camera::new(width as f64 / height as f64)` and one `Rng::new(SEED)` before the loops.
- For each row and column, the function sums `ray_colour(&camera.ray(u, v), &world, &mut rng)` over `samples` samples, with `u = (column as f64 + rng.next_f64()) / width as f64` and `v = (row as f64 + rng.next_f64()) / height as f64`, and pushes `colour / samples as f64`.
- The row loop stays `(0..height).rev()`, so `pixels[0]` is the top-left pixel.
- `main` calls `render(WIDTH, HEIGHT, SAMPLES)`. The sample count is the parameter the output plan's command line fills from `--samples`; this phase does not validate it.
- The rendered image shows the A2 scene with smooth silhouettes and a bright glass rim, with no blowout or speckles. Two runs of the same code produce identical bytes.

**Invariants kept:**
- `Cargo.toml` has no dependency, `src/` has no `unsafe`, and rendering is single-threaded.
- Every jitter value and every material draw comes from the one `Rng` created with `SEED` in `render`; there is no per-pixel or per-sample generator and no second seed source.
- Gamma 2 stays in `to_byte`. Pixel colours are summed and averaged in linear colour, never as output bytes.
- There is no second sampling path, no adaptive or stratified sampling, no accumulator type and no helper that only wraps the averaging loop.

**Tests:**
- `src/main.rs` - `the_top_row_is_sky` calls `render(32, 16, SAMPLES)` and asserts `pixels[0].z > pixels[0].x`.
- `src/main.rs` - `the_sample_count_changes_the_rendered_pixels` asserts `render(8, 4, 1) != render(8, 4, 4)`, proving the sample count reaches the jittered loop.
- `src/main.rs` - `the_same_seed_gives_the_same_pixels` asserts `render(8, 4, 4) == render(8, 4, 4)`, covering reproducible randomness through the whole render.
- The material, sphere and `rng` tests are unchanged.
- Two test functions are added, none is deleted, and one existing test is adapted.

**Files:** `src/main.rs` only. No `docs/` page changes: `docs/requirements.md` items 5 and 6 and `README.md` are accurate, and the repository map is unchanged.

**Guarantees later phases rely on:**
- `render(width, height, samples) -> Vec<Colour>` is the single render entry point; `main` passes the default 16.
- A pixel's colour is the sum of its sample colours divided by `samples as f64`, and all samples share the one seeded `Rng`.
- The closing survey Z1 checks the whole plan's materials, render loop, sampling and docs; the release closes the plan after the user test.
