## Phase A3 - Samples per pixel

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`) and A2 (`phases/done/A2-glass.md`).
**Scope:** `render` takes a sample count and averages that many jittered rays per pixel, all drawing
from the one `Rng` created per render. `main` passes a new `SAMPLES` constant of 16. The
`the_top_row_is_sky` test adapts to a small image, and two focused tests cover the sample count and
reproducibility. No command-line option, no output-format change, no new module, no scene, material
or `HitRecord` change, and no documentation page change (requirements item 5 already states the
default 16 and gamma 2).
**Gate level:** standard - a bounded render-loop change with no durable state, config, security or
data-access seam. Targeted render tests, the fast gate and the rendered-image conditional gate are
enough.
**Simplicity statement:** this phase averages a fixed default of 16 samples per pixel with a uniform
jitter inside the pixel. It does not add adaptive sampling, a sample count of zero, stratified or
low-discrepancy sampling, a command-line option, progress output, PNG writing, or a second random
source. The sample count is a parameter of `render` and is not validated or clamped; a value below 1
is not a supported input. No legacy single-sample path is kept beside the averaged one.

**Current state (verified):**
- `src/main.rs:22-25` - `WIDTH = 200`, `HEIGHT = 100`, `SEED = 7`, `MAX_BOUNCES = 50`.
- `src/main.rs:78-91` - `fn render(width: usize, height: usize) -> Vec<Colour>` creates one
  `Rng::new(SEED)`, loops rows from `height - 1` down to `0`, and for each pixel computes
  `u = column as f64 / (width - 1) as f64`, `v = row as f64 / (height - 1) as f64` and pushes
  `ray_colour(&camera.ray(u, v), &world, &mut rng)`.
- `src/main.rs:116-119` - `main` calls `render(WIDTH, HEIGHT)` and passes the pixels to
  `write_ppm`.
- `src/main.rs:121-130` - `mod tests` holds one test, `the_top_row_is_sky`, which calls
  `render(WIDTH, HEIGHT)` and asserts `pixels[0].z > pixels[0].x`.
- `src/camera.rs:31-36` - `Camera::ray(&self, u: f64, v: f64) -> Ray`, `u` and `v` in 0..=1 from the
  lower left. It is unchanged by this phase.
- `src/rng.rs:20-22` - `Rng::next_f64(&mut self) -> f64` returns a value in 0..1. For `Rng::new(7)`
  the draws are deterministic.
- `src/vec3.rs:40-45` - `Add for Vec3`; `61-66` - `Mul<f64> for Vec3`; `75-80` - `Div<f64> for
  Vec3`; `82-83` - `pub type Colour = Vec3`. Summing and dividing colours uses these existing
  operators.
- `src/main.rs:29-45` - `ray_colour` takes `&mut Rng` and uses it for every scatter. It stays as it
  is.
- `src/main.rs:93-95` - `to_byte` applies gamma 2. `97-114` - `write_ppm` writes P3. Neither changes.
- `docs/requirements.md:17-18` - item 5 already states the configurable sample count with default 16,
  jitter inside the pixel, and gamma 2 on output. `README.md` names no sample count.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the map line for `main.rs` says "scene, render loop,
  output, command line", which stays accurate for this phase's files.
- No `--samples` option or command-line parser exists in this tree. The output plan owns it.

**Read first (do not invent):**
- `src/main.rs` - whole file: constants, `ray_colour`, `scene`, `render`, `to_byte`, `write_ppm`,
  `main` and the test module.
- `src/rng.rs` - whole file: `next_f64` is the only random draw and every render creates the one
  generator.
- `src/camera.rs` - `Camera::ray` and the viewport mapping in 0..=1.
- `src/vec3.rs` - the `Add`, `Div<f64>` and `Colour` definitions named above.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/done/A1-diffuse-and-metal-materials.md` - the frozen
  render-loop and RNG contract this phase extends.
- `docs/requirements.md` items 5 and 6 - the sample count, jitter, gamma and reproducibility.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate command.

**Build plan:**
1. `src/main.rs`, constants - add `const SAMPLES: usize = 16;` after `MAX_BOUNCES` (line 25). The
   16 is the default sample count requirements item 5 states, and the output plan's `--samples`
   takes this value as its default.
2. `src/main.rs`, `render` - change the signature from
   `fn render(width: usize, height: usize) -> Vec<Colour>` to
   `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` and give it exactly this
   body:
   ```rust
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
   The jitter is one draw for `u` then one draw for `v` per sample, in that order, from the single
   per-render generator. Dividing by `width` and `height` keeps every sample inside its pixel
   (`column / width <= u < (column + 1) / width`) and inside the viewport. The order of the pixel
   loops and the `Rng::new(SEED)` call do not change.
3. `src/main.rs`, `main` - change the call to `let pixels = render(WIDTH, HEIGHT, SAMPLES);`. No
   other line in `main` changes.
4. `src/main.rs`, `mod tests` - keep `the_top_row_is_sky` and make it render a small image,
   `let pixels = render(16, 8, SAMPLES);`, keeping its assertion `pixels[0].z > pixels[0].x`. This
   keeps the fast gate quick while proving the render path with averaging.
5. `src/main.rs`, `mod tests` - add the two tests named under `Tests`. They call `render` only, so no
   other helper or exposure is added.
6. `docs/` and the repository map - no change. Requirements item 5 already states the behaviour this
   phase implements, `README.md` names no sample count, and no module is added.

**Callers / wiring to update:**
- `src/main.rs:117` `main` - passes `SAMPLES` to `render`.
- `src/main.rs:127` `the_top_row_is_sky` - passes `SAMPLES` and the small size to `render`.
- The two new tests in `src/main.rs` `mod tests` - call `render`.
- No other `render` caller exists (grep confirms `main` and the test module only). `ray_colour`,
  `scene`, `camera`, materials, `rng.rs` and `write_ppm` are unchanged.

**Config / schema / migrations:**
- None: no configuration key, CLI option, generated file or migration. `SAMPLES` is a compile-time
  constant in `src/main.rs` and `render`'s parameter is its only carrier.
- Retained records and their named consumer/owner: none. The render returns pixels to `write_ppm`
  and exits.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: adds `SAMPLES`, gives `render` a sample count and an averaging loop, updates `main` and `the_top_row_is_sky`, and adds two tests.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only. No `unsafe`. Rendering stays single-threaded.
- One `Rng::new(SEED)` per render. Every jitter draw and every scatter draw comes from that
  generator, threaded through `ray_colour` as `&mut Rng`. Never create a second generator, never
  re-seed per pixel or per sample, never call an OS or time source, and do not change `SEED`.
- Do not change the scene, the materials, `HitRecord`, `Sphere`, `ray_colour`, `sky_colour`,
  `to_byte`, `write_ppm` or the P3 output shape. Do not add a `--samples` option, argument parsing,
  progress output or PNG writing, which the output plan owns.
- Do not keep the single-sample branch beside the averaged one. Do not validate, clamp or default the
  sample count inside `render`. Do not add adaptive sampling, stratification, a runtime-configurable
  default, or a resume cache.
- Permanent code comments and docs never mention a plan or phase.
- Never stage or commit `AGENT-INSTRUCTIONS/` paths; commits touch only `src/` files.

**Tests:**
- Changed: `src/main.rs` - `the_top_row_is_sky`: renders `render(16, 8, SAMPLES)` and still asserts
  the top row is bluer than it is red.
- New in `src/main.rs` `mod tests`, two functions:
  - `the_sample_count_changes_the_averaged_pixels`: `render(8, 4, 2)` differs from
    `render(8, 4, 1)` (`assert_ne!` on the two pixel vectors). Averaging a second jittered ray
    changes the pixel, so the sample count is actually consumed.
  - `the_same_seed_renders_the_same_pixels`: `render(8, 4, 4)` twice gives equal pixel vectors. The
    per-render generator keeps the output reproducible (requirements item 6).
- Kept unchanged: the three A1 material tests, the three A2 glass tests, the two `src/sphere.rs`
  tests and the `src/rng.rs` test.
- Budget: 2 new test functions (the REPO-RULES §3a cap is three), 1 existing test adapted, 0
  deleted. No other test is added.
- Fast gate: `~/.cargo/bin/cargo test the_top_row_is_sky`,
  `~/.cargo/bin/cargo test the_sample_count_changes_the_averaged_pixels`,
  `~/.cargo/bin/cargo test the_same_seed_renders_the_same_pixels`, then
  `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`,
  `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image - required, because the render loop changed. Agent generation -
  not affected, not run.
- Slow gate (>2 minutes): none. The 200 by 100 render at 16 samples finishes in seconds.

**Acceptance test:**
- **Executor:** agent, all steps from this worktree with the available tools.
- Rendered image and reproducibility:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a3.ppm` and again
     `~/.cargo/bin/cargo run --release > /tmp/opencode/a3-repeat.ppm`; `cmp /tmp/opencode/a3.ppm
     /tmp/opencode/a3-repeat.ppm` prints nothing (same bytes).
  2. Convert with the throwaway P3-to-PNG script in `/tmp/opencode` used for A1 and A2. If it is
     missing, write the same throwaway script there; it is never committed or added to the
     repository. Run `python3 /tmp/opencode/ppm2png.py /tmp/opencode/a3.ppm /tmp/opencode/a3.png`
     and open `/tmp/opencode/a3.png` with the file-read image viewer.
  3. Expected picture: the cyan sky gradient, grey ground, matte red-brown centre sphere, grey metal
     sphere on the right and glass sphere on the left are as sharp as before, while the speckled
     single-sample noise across the surfaces and the ground is visibly reduced and object edges are
     smoother. There is no normal-gradient colouring, no uniform flat fill and no pure-white blowout
     across the whole image.
  4. If the viewer is unavailable, say so and report the failure instead of claiming the image looks
     right; do not substitute unit tests for the visual check.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `render` takes `samples`, averages that many jittered rays per pixel, and `main` passes
      `SAMPLES` (16).
- [ ] Each sample draws `u` then `v` from the one `Rng` created with `SEED` in `render`, and
      `ray_colour` receives that same generator.
- [ ] `Cargo.toml` still has no dependency, `src/` has no `unsafe`, and no second random source
      exists.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass; two renders are
      byte-identical and the image shows reduced noise and smooth edges.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 2 functions added, 1 adapted and 0
      deleted.
- [ ] `docs/requirements.md` item 5 and `README.md` are still accurate; no page or comment refers to
      a plan.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision plus tested head SHA, command
      results, omitted conditional gates with reasons, test-budget line); acceptance evidence is the
      render check above.
- [ ] On passing evidence: compress this file into `phases/done/A3-samples-per-pixel.md` (frozen
      contract only) and flip the `full-plan.md` A3 row to `done`; then continue review and advance.

**Exit:** every pixel averages 16 jittered samples by default from the shared seeded generator, the
scene renders with visibly smoother edges and less noise, and the same render twice gives identical
bytes.
