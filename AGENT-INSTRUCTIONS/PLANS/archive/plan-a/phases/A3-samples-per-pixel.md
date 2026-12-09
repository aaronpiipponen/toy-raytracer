## Phase A3 - Samples per pixel

**Status:** active.
**Depends on:** A1r (done), whose material seam and bounce loop this phase renders through.
**Scope:** `render` in `src/main.rs` takes a sample count, and every pixel averages that many rays jittered inside the pixel, all sharing the one generator seeded with `SEED = 7`; the program renders 16 samples per pixel. The top-row test adapts to the new signature, and two focused tests cover pipeline reproducibility and that the sample count reaches the pixels. No anti-aliasing filter, adaptive sampling, progress output or command-line option is added; the output plan's command line uses this `render` seam for `--samples`.
**Gate level:** standard - a bounded change to the render loop with no durable state, configuration, security or data-access seam; targeted tests, the fast gate and the rendered-image conditional gate are enough.
**Simplicity statement:** The phase adds one inner loop over a fixed sample count and one accumulation vector per pixel. The sample count is supplied by the caller; `render` does not clamp or validate it, and a count of zero is a caller error because the mean divides by it. Sampling is uniform inside the pixel, fixed per render, single-threaded, in raster order, and shares the single generator; there is no adaptive sampling, no per-pixel generator, no accumulation across runs and no post-filter.

**Current state (verified):**
- `src/main.rs:22-25` - `WIDTH: usize = 200`, `HEIGHT: usize = 100`, `SEED: u64 = 7`, `MAX_BOUNCES: usize = 50`; there is no sample constant.
- `src/main.rs:78-92` - `fn render(width: usize, height: usize) -> Vec<Colour>`; it creates one `Rng::new(SEED)`, maps `u = column as f64 / (width - 1) as f64` and `v = row as f64 / (height - 1) as f64`, takes one `ray_colour` per pixel, and pushes the result.
- `src/main.rs:29-45` - `fn ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour` follows the scattered ray for `MAX_BOUNCES`; it needs no change.
- `src/main.rs:117-120` - `fn main() -> io::Result<()>` calls `render(WIDTH, HEIGHT)` and passes the pixels to `write_ppm`.
- `src/main.rs:122-131` - the test module holds `the_top_row_is_sky`, which calls `render(WIDTH, HEIGHT)` and asserts `pixels[0].z > pixels[0].x`; it is the only other caller of `render`.
- `src/camera.rs:30-36` - `Camera::ray(&self, u: f64, v: f64) -> Ray`, with `u` and `v` in 0..=1 from the lower left.
- `src/rng.rs:7-22` - `Rng::new(seed: u64)`, `next_u64` and `next_f64`, a float in 0..1.
- `src/vec3.rs:40-80` - `Add`, `Div<f64>` and the other vector operators; `src/vec3.rs:82` - `pub type Colour = Vec3`. `Vec3` derives `Debug` and `PartialEq`, so the adapted tests can compare colours and `Vec<Colour>`.
- `docs/requirements.md` item 5 - each pixel averages a configurable number of samples (default 16), jittered inside the pixel, with gamma 2 on output. The page already states this behavior.
- `Cargo.toml` - `[dependencies]` is empty.

**Read first (do not invent):**
- `docs/requirements.md` items 1 to 6 - item 5 is this phase's behavior and item 6 requires the same options to give the same bytes.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - no dependency, all randomness from `src/rng.rs` under a fixed seed, single-threaded, no `unsafe`.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image conditional gate. Until the command-line phase lands, the rendered-image gate renders with `cargo run --release > <path>.ppm`.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/done/A1r-diffuse-and-metal-materials.md` - the frozen bounce loop, gamma and scene contract this phase keeps.
- `src/main.rs`, `src/camera.rs`, `src/rng.rs`, `src/vec3.rs` - the signatures above; use them exactly.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the changed doc comment and the new test names.

**Build plan:**
1. `src/main.rs:22-25`, constants - add `const SAMPLES: usize = 16;` between `HEIGHT` and `SEED`, so the block reads:
   ```rust
   const WIDTH: usize = 200;
   const HEIGHT: usize = 100;
   const SAMPLES: usize = 16;
   const SEED: u64 = 7;
   const MAX_BOUNCES: usize = 50;
   ```
2. `src/main.rs:78-92`, `render` - change the signature from `fn render(width: usize, height: usize) -> Vec<Colour>` to `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` and replace the body with the averaging loop:
   ```rust
   /// Every pixel's colour, row by row from the top, each the mean of its samples.
   /// A sample count of zero is invalid.
   fn render(width: usize, height: usize, samples: usize) -> Vec<Colour> {
       let world = scene();
       let camera = Camera::new(width as f64 / height as f64);
       let mut rng = Rng::new(SEED);
       let mut pixels = Vec::with_capacity(width * height);
       for row in (0..height).rev() {
           for column in 0..width {
               let mut colour = Vec3::new(0.0, 0.0, 0.0);
               for _ in 0..samples {
                   let u = (column as f64 + rng.next_f64()) / width as f64;
                   let v = (row as f64 + rng.next_f64()) / height as f64;
                   colour = colour + ray_colour(&camera.ray(u, v), &world, &mut rng);
               }
               pixels.push(colour / samples as f64);
           }
       }
       pixels
   }
   ```
   The jitter is `next_f64()` in 0..1 added to the column or row index, divided by the image size, so every sample lies inside its pixel. The one `Rng` is created before the loops and passed through every sample and pixel. The mean is `colour / samples as f64`, using the existing `Div<f64>`.
3. `src/main.rs:117-120`, `main` - call `render(WIDTH, HEIGHT, SAMPLES)`; every other line stays.
4. `src/main.rs:126-130`, `the_top_row_is_sky` - change only the call to `render(8, 4, SAMPLES)`; keep the assertion `pixels[0].z > pixels[0].x` and its message. The smaller image keeps the test cheap with 16 samples.
5. `src/main.rs`, tests - add the two tests below after `the_top_row_is_sky`, inside the existing `mod tests`.
6. Documentation - no page changes: `docs/requirements.md` item 5 already states the jittered sample average with default 16, and `README.md` does not describe sampling. Do not edit `docs/`, `README.md` or `AGENT-INSTRUCTIONS/LOCAL/project.md`.

**Callers / wiring to update:**
- `src/main.rs:118` - `main` passes `SAMPLES` as the third argument.
- `src/main.rs:128` - `the_top_row_is_sky` passes `SAMPLES` and a small image.
- `src/main.rs:36` - `ray_colour` is called inside the sample loop with the shared generator; its signature and body stay.
- No other caller of `render` exists.

**Config / schema / migrations:**
- None: no configuration key, environment variable, migration, generated file or command-line option. `SAMPLES` is a code constant; the output plan's command line later passes its own count to `render`.
- Retained records and their named consumer/owner: none. Nothing is logged, stored or hashed; the render returns pixels to `write_ppm` and exits.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: adds `SAMPLES`, makes `render` average jittered samples from one generator, passes `SAMPLES` from `main`, adapts the top-row test and adds two tests.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only. Single-threaded, no `unsafe`.
- All randomness stays in the one `Rng` created in `render` and seeded with `SEED = 7`; never create a generator per pixel or per sample, never re-seed, never use an OS or time source.
- Keep `SAMPLES = 16` as the program's count and keep the sample count an explicit `usize` parameter of `render`. Do not add command-line parsing; the output plan owns it.
- Do not clamp or validate `samples` inside `render`, and do not add a fallback for zero. The doc comment states the precondition.
- Keep `ray_colour`, `sky_colour`, `to_byte`, `write_ppm`, `scene`, `Camera`, the materials and the shapes unchanged; gamma 2 stays applied once in `to_byte`.
- Do not add an anti-aliasing filter, stratified or adaptive sampling, a post-process pass or an accumulation buffer.
- Do not change the composition of the scene or the seed's draw order outside the sample loop beyond passing the sample count through.
- Permanent code comments and docs never mention a plan or phase. Add no comment that narrates this change.

**Tests:**
- New (2 functions, inside the phase's §3a cap):
  - `src/main.rs` `the_same_options_render_identical_pixels` - `assert_eq!(render(4, 2, 4), render(4, 2, 4));` proves that one shared seeded generator and the sampling loop give the same bytes for the same options (requirement 6).
  - `src/main.rs` `the_sample_count_changes_the_pixels` - `assert_ne!(render(2, 2, 1), render(2, 2, 16));` proves the sample count reaches the pixel loop rather than being ignored.
- Adapted: `src/main.rs` `the_top_row_is_sky` - renders `8, 4, SAMPLES`; its assertion and message are unchanged.
- Kept unchanged: `src/material.rs` six tests; `src/sphere.rs` two tests; `src/rng.rs` test.
- Budget: 2 new test functions, 0 deleted. The averaging arithmetic itself is observed in the rendered-image acceptance, which shows smooth edges where a single sample leaves grain.
- Fast gate: `~/.cargo/bin/cargo test`, then `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image - required, because the render loop changed; agent generation - not affected, not run.
- Slow gate (>2 minutes): none; a 200x100 render at 16 samples finishes in seconds in release mode.

**Acceptance test:**
- **Executor:** agent (all steps run from this worktree with the available tools).
- Rendered image and reproducibility:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a3.ppm` and again
     `~/.cargo/bin/cargo run --release > /tmp/opencode/a3-repeat.ppm`; `cmp /tmp/opencode/a3.ppm /tmp/opencode/a3-repeat.ppm`
     must print nothing (same bytes, requirement 6).
  2. Convert for viewing with a throwaway stdlib script in `/tmp/opencode` (never committed or added to the repository). Reuse the P3 to PNG converter from the A1r or A2 acceptance run, or write an equivalent one, and run it on `/tmp/opencode/a3.ppm` to produce `/tmp/opencode/a3.png`; open that file with the image reader.
  3. Expected picture: the same composition as A2, the matte centre sphere, matte ground, metal sphere on the right and the glass sphere on the left showing the sky and ground refracted with a bright rim. Sphere silhouettes, the glass rim and the ground horizon are visibly smoother than a single sample leaves them, with clearly less grain on flat regions. No flat opaque colour fills the glass sphere, no normal-gradient colours, and no unexplained black regions. A few isolated dark pixels at the glass edge and where total internal reflection sends a ray into the sky remain correct.
  4. Remove the scratch files created in `/tmp/opencode` (`a3.ppm`, `a3-repeat.ppm`, `a3.png`, and the converter script if this run created it).
- If step 2's viewer is unavailable, say so and report the failure instead of claiming the image looks right; do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `render` takes `(width, height, samples)`, and each pixel is the mean of `samples` rays whose `u` and `v` are jittered inside the pixel by `next_f64()`.
- [ ] One `Rng::new(SEED)` is created in `render` and shared by every sample and pixel; `SEED` stays 7 and `SAMPLES` stays 16 for the program.
- [ ] `ray_colour`, `to_byte`, `write_ppm`, the scene and the materials are unchanged; gamma 2 is still applied once in `to_byte`.
- [ ] `Cargo.toml` still has no dependency and `src/` has no `unsafe`.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 2 added and 0 deleted test functions.
- [ ] `docs/requirements.md` and `README.md` are still accurate, and no page or comment refers to a plan.
- [ ] Scratch files from the acceptance run are removed.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision plus tested head SHA, command results, omitted conditional gates with reasons, test-budget line); acceptance evidence is the two-render byte comparison plus the inspected image.
- [ ] On passing evidence: compress this file into `phases/done/A3-samples-per-pixel.md` (frozen contract only) and flip the `full-plan.md` row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote the next phase and detail it, unless the next row is the user-test phase; then leave its `UT` row `ready` and report it, because it has no phase document.

**Exit:** every pixel is the mean of its 16 jittered samples from the one seeded generator; the rendered image keeps the same scene as A2 with visibly smoother edges, and the same options render identical bytes.
