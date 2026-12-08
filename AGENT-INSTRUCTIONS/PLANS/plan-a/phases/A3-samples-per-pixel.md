## Phase A3 - Samples per pixel

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`) and A2 (`phases/done/A2-glass.md`); the render loop, scene and materials at tested head `ec4c5d1`.
**Scope:** extend `render` in `src/main.rs` with a sample count. Each pixel averages that many rays jittered inside the pixel, all drawn from the one seeded `Rng`. `main` renders with the default of 16 samples. No command-line option, PNG writer, progress output, new material or new scene object.
**Gate level:** standard. The phase changes bounded runtime rendering behavior in `src/main.rs` only, with no durable state, configuration, migration, security or data-access seam. Targeted render tests, the fast gate and the rendered-image conditional gate are enough.
**Simplicity statement:** the phase adds one parameter, one constant and the per-pixel averaging loop. It accepts the sample count as given and does not validate, clamp or guard it: the command-line phase rejects a zero or bad `--samples` value before it reaches this function. It does not handle a second camera, adaptive sampling, jittered lights, progress output, PNG output or a command line. No second render path, no per-pixel generator and no fallback colour is added.

**Current state (verified):**
- `src/main.rs:22-25` - `const WIDTH: usize = 200;`, `const HEIGHT: usize = 100;`, `const SEED: u64 = 7;`, `const MAX_BOUNCES: usize = 50;`. There is no sample-count constant.
- `src/main.rs:29-45` - `fn ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour` follows the scattered path and returns the colour or the sky gradient; it draws every material random from the passed `rng`.
- `src/main.rs:79-92` - `fn render(width: usize, height: usize) -> Vec<Colour>` creates the world, `Camera::new(width as f64 / height as f64)` and one `Rng::new(SEED)`, then for each row and column computes `u = column as f64 / (width - 1) as f64`, `v = row as f64 / (height - 1) as f64`, and pushes `ray_colour(&camera.ray(u, v), &world, &mut rng)`.
- `src/main.rs:117-120` - `fn main() -> io::Result<()>` calls `render(WIDTH, HEIGHT)` and `write_ppm`.
- `src/main.rs:126-130` - `the_top_row_is_sky` calls `render(WIDTH, HEIGHT)` and asserts `pixels[0].z > pixels[0].x`.
- `src/camera.rs:31-36` - `pub fn ray(&self, u: f64, v: f64) -> Ray` takes `u` and `v` in 0..=1 from the lower left.
- `src/rng.rs:20-22` - `pub fn next_f64(&mut self) -> f64` returns a value in 0..1.
- `src/vec3.rs:40-45` - `impl Add for Vec3`; `src/vec3.rs:75-80` - `impl Div<f64> for Vec3`; `src/vec3.rs:82` - `pub type Colour = Vec3;`. So `colour + ray_colour(...)` and `colour / samples as f64` already work.
- `src/hittable.rs:36-47` - `HittableList::hit` returns the nearest hit; unchanged by this phase.
- `docs/requirements.md:17-19` - item 5 states that each pixel averages a configurable number of samples (default 16) jittered inside the pixel, with gamma 2 on output, and item 6 states that all randomness comes from the seeded generator with a fixed value.

**Read first (do not invent):**
- `src/main.rs` - the exact `render`, `main`, constants and test above. Change only the pieces named in the build plan.
- `src/camera.rs` - `Camera::ray(u, v)` with both values in 0..=1 from the lower left; the jitter stays inside that range.
- `src/rng.rs` - `Rng::new(seed: u64)` and `next_f64(&mut self) -> f64` in 0..1; the one generator for jitter and materials.
- `src/vec3.rs` - `Vec3::new`, `Add for Vec3`, `Div<f64> for Vec3` and `Colour`; no new helper is needed for the sum and average.
- `docs/requirements.md` items 5 and 6 - sample averaging, jitter, default 16, gamma 2 and reproducible randomness.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - no dependency, reproducible randomness from `src/rng.rs` under a fixed seed, single-threaded, no `unsafe`.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image conditional gate command.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the `render` doc comment and the test names.

**Build plan:**
1. `src/main.rs`, constants - add `const SAMPLES: usize = 16;` directly after `const HEIGHT: usize = 100;`. Keep `WIDTH`, `HEIGHT`, `SEED` and `MAX_BOUNCES` unchanged.
2. `src/main.rs`, `render` - change `fn render(width: usize, height: usize) -> Vec<Colour>` to `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`.
   - Replace its doc comment with `/// Return every pixel's colour, averaged over `samples` rays jittered inside the pixel, row by row from the top.`
   - Keep the world, camera and single `Rng::new(SEED)` where they are, before the loops. Replace the inner loop body with:
     ```rust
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
     ```
   - Each sample draws its own `u` and `v` from the shared `rng`. The row loop keeps `(0..height).rev()` so `pixels[0]` is the top-left pixel. The jittered `u` and `v` lie in `[column / width, (column + 1) / width)` and `[row / height, (row + 1) / height)`, both inside 0..1.
3. `src/main.rs`, `main` - change `let pixels = render(WIDTH, HEIGHT);` to `let pixels = render(WIDTH, HEIGHT, SAMPLES);`. No other change to `main`, `to_byte` or `write_ppm`.
4. `src/main.rs`, tests - adapt and add exactly the tests listed under Tests. Change nothing else in the file.

**Callers / wiring to update:**
- `src/main.rs:118` `main` - passes the new `SAMPLES` argument.
- `src/main.rs:128` `the_top_row_is_sky` - the only test caller of `render`; passes a sample count and keeps its assertion.
- `render` is private to `src/main.rs`; no other module imports it and no other caller exists. `ray_colour`, `Camera::ray` and every material keep their signatures.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or CLI option. `SAMPLES` is a constant and the `samples` argument is the seam the output plan's command line will fill from `--samples`; that parser and its default validation belong to the output plan.
- Retained records and their named consumer/owner: none. Nothing is logged, stored or hashed; the render returns pixels to `write_ppm` and exits.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: adds `SAMPLES`, extends `render` with a sample count and jittered per-pixel averaging, updates the `main` call, and adapts one test plus adds two.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only. Single-threaded, no `unsafe`.
- One `Rng::new(SEED)` per `render`, created once before the loops. Every jitter value and every material draw comes from that one generator. Never create a generator per pixel or per sample, never re-seed, never use an OS or time source.
- The jitter uses exactly `(coordinate + rng.next_f64()) / size`; do not clamp it, do not recentre it and do not sample outside the pixel.
- Do not validate, clamp or guard `samples`. A sample count of zero is unsupported; the command-line phase rejects a bad `--samples` value before it reaches `render`.
- Keep gamma 2 in `to_byte`; average the linear colours and never average output bytes or mix the two.
- Do not change the camera, the scene, the materials, the bounce limit, `ray_colour`, `to_byte`, `write_ppm` or the constants other than adding `SAMPLES`.
- No second sampling path, no adaptive or stratified sampling, no accumulator type, no helper that only wraps the averaging loop.
- No command-line parsing, PNG writer, progress output, new object, bounding box or texture coordinate. The output plan and the geometry plan own those.
- Permanent code comments and docs never mention a plan or phase. `docs/requirements.md` and `README.md` are already accurate and stay unchanged.

**Tests:**
- New/changed/deleted, within the REPO-RULES §3a cap of three new test functions:
  - Adapted: `src/main.rs` - `the_top_row_is_sky`: call `render(32, 16, SAMPLES)` instead of `render(WIDTH, HEIGHT)`; keep the assertion `pixels[0].z > pixels[0].x`. The top row points upward at this size, so it is sky.
  - New: `src/main.rs` - `the_sample_count_changes_the_rendered_pixels`: `let one = render(8, 4, 1); let four = render(8, 4, 4); assert_ne!(one, four);`. A fixed seed makes this deterministic. The test proves the parameter reaches the sampling loop and that samples are jittered, because identical central rays would average back to the one-sample colour.
  - New: `src/main.rs` - `the_same_seed_gives_the_same_pixels`: `assert_eq!(render(8, 4, 4), render(8, 4, 4));`, covering requirement 6 through the whole render.
  - Kept unchanged: `src/material.rs` (5 tests), `src/sphere.rs` (3 tests), `src/rng.rs` - `the_same_seed_gives_the_same_sequence`.
  - Budget: 2 new test functions (below the §3a maximum of three), 0 deleted, 1 existing test adapted. No other test is added.
- Fast gate: `~/.cargo/bin/cargo test the_top_row_is_sky`, `~/.cargo/bin/cargo test the_sample_count_changes_the_rendered_pixels`, `~/.cargo/bin/cargo test the_same_seed_gives_the_same_pixels`, then `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image - required, because the render loop changed. Agent generation - not affected, not run.
- Slow gate (>2 minutes): none; the 200x100 release render at 16 samples finishes in seconds.

**Acceptance test:**
- **Executor:** agent (all steps run from this worktree with the available tools).
1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a3.ppm` and again
   `~/.cargo/bin/cargo run --release > /tmp/opencode/a3-repeat.ppm`; `cmp /tmp/opencode/a3.ppm /tmp/opencode/a3-repeat.ppm` must print nothing (same bytes, requirement 6).
2. Convert for viewing. When `/tmp/opencode/ppm2png.py` exists, run
   `python3 /tmp/opencode/ppm2png.py /tmp/opencode/a3.ppm /tmp/opencode/a3.png`. Otherwise write an equivalent one-off converter in `/tmp/opencode` with the standard library (parse the `P3` header and pixel integers, write an 8-bit RGB PNG with `IHDR`, an `IDAT` chunk holding `zlib.compress` of each row prefixed by a zero filter byte, and `IEND`, with CRC via `zlib.crc32`) and run it with the same arguments. Delete the converter afterwards. Never commit it or add it to the repository.
3. Open `/tmp/opencode/a3.png` with the file-read image viewer. Expected picture: the A2 scene with the matte red-brown centre sphere, the grey ground, the metal sphere on the right and the clear glass sphere on the left. Sphere silhouettes and the glass rim are smooth rather than stair-stepped, the sky and ground seen through the glass are bent near the rim, and the rim is brighter than the glass centre. No pure-white blowout and no black speckles. The matte and metal surfaces keep the A2 look.
- If the viewer is unavailable, say so and report the failure instead of claiming the image looks right; do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `render(width: usize, height: usize, samples: usize) -> Vec<Colour>` averages exactly `samples` jittered rays per pixel, drawing each sample's `u` and `v` from the one `Rng` created with `SEED`.
- [ ] `main` calls `render(WIDTH, HEIGHT, SAMPLES)` with `SAMPLES = 16`; the other constants are unchanged.
- [ ] Every pixel's colour is the sum of its sample colours divided by `samples as f64`; gamma 2 stays in `to_byte`.
- [ ] No CLI parsing, PNG writer, progress output, new material or new scene object is added.
- [ ] `Cargo.toml` still has no dependency and `src/` has no `unsafe`; rendering stays single-threaded and reproducible.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass; two renders of the same code produce identical bytes.
- [ ] Test budget respected (REPO-RULES §3a); the receipt reports 2 added, 0 deleted and 1 adapted test function.
- [ ] `docs/requirements.md` and `README.md` are still accurate and unchanged; the repository map is unchanged and accurate; no page or comment refers to a plan.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision plus tested head SHA, command results, omitted conditional gates with reasons, test-budget line); the acceptance steps above are its image evidence.
- [ ] On passing evidence: compress this file into `phases/done/A3-samples-per-pixel.md` (frozen contract only) and flip the `full-plan.md` A3 row to `done`.

**Exit:** `render` averages 16 jittered samples per pixel by default from the one seeded generator, the rendered image has smooth edges with the diffuse, metal and glass scene, the same options give the same bytes, and the gates are green.
