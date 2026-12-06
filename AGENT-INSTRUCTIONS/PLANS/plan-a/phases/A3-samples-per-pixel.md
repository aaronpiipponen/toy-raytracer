## Phase A3 - Samples per pixel

**Status:** active.
**Depends on:** A1 (`done/A1-diffuse-and-metal-materials.md`) and A2 (`done/A2-glass.md`): the `render` loop, `ray_colour`, `to_byte` gamma 2, the fixed `SEED`, the single `Rng` in `render`, and the four-sphere scene in `src/main.rs`.
**Scope:** make `render` take a sample count; each pixel averages that many rays jittered inside the pixel, all from the one seeded generator; the fixed scene renders with 16 samples. The scene, materials, camera, gamma, output format and command line are unchanged.
**Gate level:** standard - a bounded change to the render loop with one conditional rendered-image gate; no schema, configuration, durable data or trust boundary.
**Simplicity statement:** The render loop takes the sample count as an argument and assumes at least one sample; there is no zero-sample branch, no validation, no adaptive or stratified sampling and no per-pixel generator. The only input to configure samples is the `render` argument, because the command line belongs to the output plan.

**Current state (verified):**
- `src/main.rs:22-25` - `const WIDTH: usize = 200;`, `const HEIGHT: usize = 100;`, `const SEED: u64 = 7;`, `const MAX_BOUNCES: usize = 50;`.
- `src/main.rs:79-93` - `fn render(width: usize, height: usize) -> Vec<Colour>`: creates `scene()`, `Camera::new(width as f64 / height as f64)` and one `let mut rng = Rng::new(SEED);`, then for each row from the top and each column computes `u = column as f64 / (width - 1) as f64`, `v = row as f64 / (height - 1) as f64`, and pushes `ray_colour(&camera.ray(u, v), &world, &mut rng)`; one ray per pixel.
- `src/main.rs:95-97` - `fn to_byte(channel: f64) -> u8` applies gamma 2 with `(255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8`; unchanged by this phase.
- `src/main.rs:118-121` - `fn main() -> io::Result<()>` calls `render(WIDTH, HEIGHT)` and writes the PPM.
- `src/main.rs:123-132` - `mod tests` holds `the_top_row_is_sky`, which calls `render(WIDTH, HEIGHT)` and asserts the first pixel's `z > x`.
- `src/camera.rs:31-36` - `pub fn ray(&self, u: f64, v: f64) -> Ray` maps `u` and `v` in 0..=1 from the lower left to a ray.
- `src/rng.rs:19-22` - `pub fn next_f64(&mut self) -> f64` returns a value in 0..1 from the seeded generator.
- `src/vec3.rs:40-45` - `impl Add for Vec3`; `src/vec3.rs:75-80` - `impl Div<f64> for Vec3`; `src/vec3.rs:5` - `Vec3` derives `PartialEq`; `src/vec3.rs:82-83` - `pub type Colour = Vec3;`.
- `docs/requirements.md:17-18` - requirement 5 already states the contract: each pixel averages a configurable number of samples (default 16), jittered inside the pixel, with gamma 2 correction on output.
- `README.md:1-10` - describes one fixed scene and `cargo run`; still accurate with a nonzero sample count.

**Read first (do not invent):**
- `src/main.rs` - the exact `render` body, `const` block, `main` call and the test module; this is the only file the phase changes.
- `src/camera.rs` - `Camera::ray(u, v)` takes `u` and `v` in 0..=1; the jitter stays in that range.
- `src/rng.rs` - `next_f64()` in 0..1; every jitter value comes from the `rng` already created in `render`.
- `src/vec3.rs` - `Add`, `Div<f64>` and `PartialEq` on `Colour`, used to accumulate and average samples and to compare two renders in a test.
- `docs/requirements.md` - requirement 5 is the contract; requirement 6 keeps all randomness in `src/rng.rs` seeded with a fixed value.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the rendered-image conditional gate and the PPM form used until the command-line phase lands.

**Build plan:**
1. `src/main.rs:22-25`, `const` block - add the default sample count after `MAX_BOUNCES`:
   ```rust
   const SAMPLES: usize = 16;
   ```
2. `src/main.rs:79-93`, `render` - change the signature and loop to average jittered samples:
   ```rust
   /// Every pixel's colour, row by row from the top, each the average of `samples` jittered rays.
   fn render(width: usize, height: usize, samples: usize) -> Vec<Colour> {
       let world = scene();
       let camera = Camera::new(width as f64 / height as f64);
       let mut rng = Rng::new(SEED);
       let mut pixels = Vec::with_capacity(width * height);
       for row in (0..height).rev() {
           for column in 0..width {
               let mut colour = Vec3::new(0.0, 0.0, 0.0);
               for _ in 0..samples {
                   let u = (column as f64 + rng.next_f64()) / (width - 1) as f64;
                   let v = (row as f64 + rng.next_f64()) / (height - 1) as f64;
                   colour = colour + ray_colour(&camera.ray(u, v), &world, &mut rng);
               }
               pixels.push(colour / samples as f64);
           }
       }
       pixels
   }
   ```
   The offset `rng.next_f64()` moves the sample inside the pixel, in 0..1 of one pixel step. The same `rng` is used for every pixel and every sample, so the render stays reproducible and every random value still comes from the seeded generator.
3. `src/main.rs:119`, `main` - call `render(WIDTH, HEIGHT, SAMPLES)`.
4. `src/main.rs`, `mod tests` - replace the body of `the_top_row_is_sky` with a small image so the test does not render a full frame:
   ```rust
   let pixels = render(8, 4, SAMPLES);
   assert!(pixels[0].z > pixels[0].x, "the sky is bluer than it is red");
   ```
   Keep its name and intent.
5. `src/main.rs`, `mod tests` - add the two tests in the Tests section below.
6. Docs - no page changes. Re-read `docs/requirements.md` item 5 and `README.md` and confirm both stay accurate: requirement 5 already states the sampling contract and the README still describes one fixed scene. Do not edit either.

**Callers / wiring to update:**
- `src/main.rs:119` - `main` passes `SAMPLES` to `render`.
- `src/main.rs:129` - `the_top_row_is_sky` passes a sample count to the new `render` signature.
- No other caller: `render` is called only from `main` and the main test module (`grep -n "render(" src/main.rs`).

**Config / schema / migrations:**
- None. `SAMPLES` is a fixed source constant, not a configuration key; the output plan's command line supplies `--samples` later.
- Retained records and their named consumer/owner: none. The phase adds no record, receipt or stored field.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: `render` takes a sample count and averages jittered samples, `SAMPLES` constant, `main` call, one adapted test and two new tests.
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add a dependency to `Cargo.toml`; everything uses the standard library.
- Do not create a second or per-pixel RNG: the one `let mut rng = Rng::new(SEED);` in `render` drives every jitter and every material scatter, so the same options keep producing the same bytes.
- Do not change the scene, the materials, `ray_colour`, `to_byte`, the camera, the output format or the command line.
- Do not add sample-count validation, a zero-sample branch, adaptive sampling, stratification or a second render path.
- Do not implement `--samples` or any argument parsing; the default sample count lives in the `SAMPLES` constant until the output plan adds the command line.
- Do not write plan or phase references into code, comments or docs.
- Do not add more than the two new tests; do not rewrite unrelated tests.

**Tests:**
- New: `src/main.rs` - `the_same_options_render_the_same_pixels`: `assert_eq!(render(8, 4, 4), render(8, 4, 4));` proves the sampled render is reproducible from the fixed seed and the shared generator.
- New: `src/main.rs` - `more_samples_reduce_the_noise_between_neighbouring_pixels`: render one small image at one sample and one at 16 samples (`render(16, 8, 1)` and `render(16, 8, 16)`), sum the colour distance between horizontally adjacent pixels within each row, and assert the 16-sample sum is smaller. This is the deterministic smoothing evidence at the fixed seed.
  ```rust
  fn noise(pixels: &[Colour]) -> f64 {
      let mut total = 0.0;
      for row in 0..8 {
          for column in 0..15 {
              let left = pixels[row * 16 + column];
              let right = pixels[row * 16 + column + 1];
              total += (left - right).length();
          }
      }
      total
  }
  ```
  Define `noise` inside the test function.
- Changed: `src/main.rs` - `the_top_row_is_sky`: render a small image and pass `SAMPLES`; same assertion.
- Reuse no other test; change or delete none beyond step 4.
- Fast gate: `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered-image gate required because the render loop changes. Run `~/.cargo/bin/cargo run --release > /tmp/opencode/a3-render.ppm` (the PPM form used until the command-line phase lands). Viewing is part of the user test below. Not a slow gate: 200 by 100 at 16 samples stays well under two minutes in release.
- Slow gate (>2 minutes): none.

**User test (acceptance):**
- **Executor:** agent.
- Render the fixed scene with the 16-sample default: `~/.cargo/bin/cargo run --release > /tmp/opencode/a3-render.ppm`.
- Convert that PPM to a PNG in `/tmp/opencode` with a throwaway standard-library Python/zlib snippet kept out of the repository (no PPM viewer is installed), or use any available image viewer, and open the PNG with the Read tool.
- Confirm: the single-sample speckle on the red sphere, the ground, the metal sphere and the glass sphere
  is greatly reduced (16 samples is still slightly noisy, which is expected at this default), the sphere
  edges and the glass rim are smooth, the glass still bends the horizon and the neighbouring sphere, and
  the scene composition and colours are the same as the A2 image.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `render` takes the sample count, averages that many jittered rays per pixel, and draws every random value from the single `Rng::new(SEED)` created in `render`.
- [ ] The fixed scene renders with `SAMPLES = 16`; two renders with the same options give equal pixels.
- [ ] `docs/requirements.md` and `README.md` were re-read and remain accurate with no edit.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a): two new test functions, one adapted test; receipt reports functions added/deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate and the justified rendered-image conditional gate pass.
- [ ] No dependency, no `unsafe`, no second RNG stream, no command-line change, no unrelated file changed.
- [ ] Safety commit on `plan-a`.
- [ ] Revision-bound verification receipt exists; user test has passing evidence.
- [ ] On passing evidence: compress this file into `done/A3-samples-per-pixel.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.

**Exit:** every pixel averages 16 jittered rays from the one seeded generator by default, the same options render the same bytes, and the fixed scene renders without single-sample speckle while keeping the glass and metal behavior.
