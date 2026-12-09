## Phase A3 - Samples per pixel

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`), which leaves `render` drawing one
ray per pixel through a pixel centre and owns the one seeded `Rng`.
**Scope:** `render` takes a sample count and averages that many rays per pixel, each ray jittered
inside the pixel's cell, all jitter and scattering drawn from the single `Rng` that `render` creates.
The call site passes the `16` default. The render loop's coordinates, the scene, the materials, the
hit record, the camera and the gamma 2 output are unchanged.
**Gate level:** standard - bounded change to the render loop inside one binary, no new dependency, no
data or trust boundary. The rendered-image conditional gate applies because the sampling seam
changes.
**Simplicity statement:** the sample count is a plain `usize` parameter and the only caller passes the
constant `16`. A count of zero is not supported and gets no guard, because no code path produces one
and the command line that will parse and reject bad values belongs to the output plan. The phase adds
no averaging buffer, no per-pixel helper for tests, no progress line, no command-line option and no
alternative random source; it deletes the single-ray-per-pixel loop body it replaces.

**Current state (verified):**
- `src/main.rs:22-25` - `const WIDTH: usize = 200;`, `const HEIGHT: usize = 100;`, `const SEED: u64 = 7;`,
  `const MAX_BOUNCES: usize = 50;`.
- `src/main.rs:74-87` - `fn render(width: usize, height: usize) -> Vec<Colour>` creates `scene()`,
  `Camera::new(width as f64 / height as f64)` and one `Rng::new(SEED)`, then for each row and column
  computes `let u = column as f64 / (width - 1) as f64;` and
  `let v = row as f64 / (height - 1) as f64;` and pushes
  `ray_colour(&camera.ray(u, v), &world, &mut rng)`.
- `src/main.rs:112-115` - `fn main() -> io::Result<()>` calls `render(WIDTH, HEIGHT)` and writes the
  PPM to standard output.
- `src/main.rs:89-91` - `fn to_byte(channel: f64) -> u8` clamps to `0..=1` and applies gamma 2 with
  `sqrt`.
- `src/main.rs:121-125` - test `the_top_row_is_sky` calls `render(WIDTH, HEIGHT)` and asserts
  `pixels[0].z > pixels[0].x`.
- `src/rng.rs:20-22` - `pub fn next_f64(&mut self) -> f64` returns a value in `0..1`.
- `src/camera.rs:31-36` - `pub fn ray(&self, u: f64, v: f64) -> Ray` maps `u` and `v` in `0..=1` from
  the lower left of the viewport to a ray.

**Read first (do not invent):**
- `src/main.rs` - the whole file; `render`, `to_byte`, `main` and the test module are the only code this
  phase changes.
- `src/rng.rs` - `Rng::new(seed: u64)` and `next_f64(&mut self) -> f64` in `0..1`; this is the only
  random source and its draw order decides the image bytes.
- `src/camera.rs` - `Camera::ray(u, v)` accepts any `u` and `v`, so a jittered position slightly
  outside `0..=1` is a valid ray.
- `src/vec3.rs` - `Colour` is `Vec3`, which has `Add`, `Mul<f64>` and `Div<f64>`, so averaging is
  `sum / samples as f64`.
- `docs/requirements.md` items 5, 6 and 14 - the sample average with default 16, the single seeded
  generator, and the gate commands.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/done/A1-diffuse-and-metal-materials.md` - the frozen
  `render`, `Rng` and gamma contract this phase extends.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image conditional gate,
  including the PPM command that applies until the command-line phase lands.

**Build plan:**
1. `src/main.rs`, constants - add `const SAMPLES: usize = 16;` directly after `const HEIGHT`.
2. `src/main.rs`, `render` - change the signature from
   `fn render(width: usize, height: usize) -> Vec<Colour>` to
   `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`. Keep the existing
   `scene()`, `Camera::new` and `Rng::new(SEED)` lines and the row/column loops. Replace the single
   `u`/`v`/`pixels.push` body with a per-pixel sum:
   - start `let mut colour = Vec3::new(0.0, 0.0, 0.0);`
   - for each of `samples` iterations draw `let u = (column as f64 + rng.next_f64() - 0.5) / (width - 1) as f64;`
     and `let v = (row as f64 + rng.next_f64() - 0.5) / (height - 1) as f64;`
   - add `ray_colour(&camera.ray(u, v), &world, &mut rng)` to `colour`
   - push `colour / samples as f64` once per pixel.
   The `- 0.5` centres the jitter on the pixel centre the old loop used, so each sample lies inside
   that pixel's cell. Do not clamp `u` or `v`.
3. `src/main.rs`, `render` doc comment - state that each pixel averages `samples` jittered rays.
4. `src/main.rs:113`, `main` - call `render(WIDTH, HEIGHT, SAMPLES)`.
5. `src/main.rs`, tests - adapt `the_top_row_is_sky` to `render(WIDTH, HEIGHT, SAMPLES)` and add the
   two tests in the `Tests` section below.
6. Documentation - no `docs/` page or `README.md` edit. `docs/requirements.md` item 5 already states
   the average, the default 16 and gamma 2, and `README.md` names no options.

**Callers / wiring to update:**
- `src/main.rs:113` - the only caller of `render`; pass `SAMPLES`.
- `src/main.rs:123` - test `the_top_row_is_sky`; pass `SAMPLES`.

**Config / schema / migrations:**
- none. No configuration key, schema or migration exists in this repository.
- Retained records and their named consumer/owner: none; the phase stores nothing.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: `render` gains a sample count and averages jittered rays per pixel, `SAMPLES = 16` is added and passed at the call site, and the render tests adapt and grow
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; the crate stays standard library only.
- Do not add a random source. Every jitter offset and every scattering draw comes from the one `Rng`
  created by `render` with `SEED`, so the same options produce the same bytes. Do not reseed per pixel,
  per row or per sample.
- Keep `to_byte` and its gamma 2 `sqrt` unchanged; do not add sRGB or any other transfer function.
- Do not add `--samples`, option parsing, output-format selection, a progress line, a PNG writer or any
  other command-line work; those belong to the output plan. The default is the `SAMPLES` constant
  passed by `main`.
- Do not add a zero-sample guard, clamping of `u`/`v`, sample-count validation or a second render path.
- Do not change `scene`, the materials, `HitRecord`, `Sphere`, `Camera` or `ray_colour`.
- Keep rendering single-threaded and add no `unsafe`.

**Tests:**
- New/changed/deleted in `src/main.rs` (test budget: 2 new functions, 1 adapted, 0 deleted):
  - `the_same_options_render_the_same_pixels` (new): `render(8, 4, 4)` twice and assert the two
    `Vec<Colour>` values are equal; proves one seeded generator keeps a multi-sample render
    reproducible.
  - `more_samples_change_the_pixels` (new): render `(8, 4, 1)` and `(8, 4, 16)` and assert at least
    one pixel differs; proves the sample count reaches the render and jittered samples are averaged.
  - `the_top_row_is_sky` (changed): call `render(WIDTH, HEIGHT, SAMPLES)`; the assertion stays
    `pixels[0].z > pixels[0].x`.
- Fast gate: `cargo test the_same_options_render_the_same_pixels`, `cargo test more_samples_change_the_pixels`,
  `cargo test the_top_row_is_sky`, then `cargo build`, `cargo test`, `cargo clippy -- -D warnings`,
  `cargo fmt --check` and `git diff --check`.
- Conditional gates: the rendered-image gate, because the render loop and sampling change. Run
  `cargo run --release > /tmp/opencode/render.ppm` (the PPM form in `AGENT-INSTRUCTIONS/LOCAL/gates.md`
  applies until the command-line phase lands) and follow the `Acceptance test` inspection below.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- The rendered-image gate is the acceptance proof; no separate manual check is needed.
1. Run `cargo run --release > /tmp/opencode/render.ppm` from the worktree.
2. Write a throwaway `/tmp/opencode/ppm_to_png.py` that reads the P3 file with the Python standard
   library (`zlib`, `struct`) and writes `/tmp/opencode/render.png`, then open the PNG with the image
   reader.
3. Confirm the image is 200 by 100, shows the matte red-brown centre sphere, the matte grey ground and
   the grey metal sphere, that the horizon and the sphere outlines show graded edge pixels rather than
   single-colour stair steps, and that no pixel is black except a few absorbed metal reflections or
   rays at the bounce limit.
4. Delete `/tmp/opencode/render.ppm`, `/tmp/opencode/render.png` and `/tmp/opencode/ppm_to_png.py`.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a `standard` are satisfied.
- [ ] `render(WIDTH, HEIGHT, SAMPLES)` fills `SAMPLES = 16`; `render(width, height, samples)` averages
  `samples` jittered rays per pixel and no other jitter or random source exists.
- [ ] `to_byte` still applies gamma 2 with `sqrt`; the scene, materials, hit record, sphere and camera
  are unchanged.
- [ ] No dependency, command-line option, output-format or progress code is added.
- [ ] Named tests pass; the receipt reports 2 test functions added and 1 adapted.
- [ ] Test budget respected (REPO-RULES §3a); any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate pass; the image was inspected as the
  acceptance step.
- [ ] No `docs/` page is stale or wrong; no documentation edit was needed and none refers to a plan.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists; acceptance evidence exists.
- [ ] On passing evidence: compress this file into `phases/done/A3-samples-per-pixel.md` (frozen
  contract only) and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote the next phase and detail it, unless
  the next row is the user-test phase.

**Exit:** the default render averages 16 jittered rays per pixel from one seeded generator, the image
shows smooth outlines, and A3 is ready to compress into `phases/done/` with `A2` still `planned`.
