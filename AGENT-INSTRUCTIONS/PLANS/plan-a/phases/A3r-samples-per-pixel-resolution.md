## Phase A3r - Samples per pixel resolution

**Status:** active.
**Depends on:** A1 (`done/A1-diffuse-and-metal-materials.md`) for the seeded `Rng` and the bounce loop, A2 (`done/A2-glass.md`) for the material set already in the tree, and the shared design `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`.
**Scope:** implement A3's contract on branch `plan-a` in its interim state: `render` takes a sample count and averages that many rays jittered inside each pixel from one seeded generator, and `main` passes the `SAMPLES = 16` default. `render` keeps its `Vec<Colour>` return and `main` keeps its existing `fn main() -> io::Result<()>` for the PPM write. No command line, no progress output, no `io::Result` render signature, no PNG writer, no `pub(crate) to_byte`, and no plan-c symbol. The release merge owns the union `src/main.rs` described in the shared design.
**Gate level:** standard - the render loop changes runtime output for every pixel, with no durable state, configuration, schema or security seam. A determinism test, the fast gate and the rendered-image conditional gate are enough.
**Simplicity statement:** the sampler is one inner loop inside `render`. It adds no new module, trait, weighting function, per-sample buffer, thread pool, seed juggling or progress reporting. The jitter uses the same `Rng` instance that `ray_colour` already consumes. `samples == 0` is not guarded: the caller passes a positive count, and command-line validation belongs to the output plan.

**Current state (verified):**
- `src/main.rs:22-25` - `const WIDTH: usize = 200;`, `const HEIGHT: usize = 100;`, `const SEED: u64 = 7;`, `const MAX_BOUNCES: usize = 50;`. The branch has no `SAMPLES` constant.
- `src/main.rs:79-93` - `fn render(width: usize, height: usize) -> Vec<Colour>` creates one `Rng::new(SEED)`, loops `for row in (0..height).rev()`, then `for column in 0..width`, computes `let u = column as f64 / (width - 1) as f64;`, `let v = row as f64 / (height - 1) as f64;`, and pushes `ray_colour(&camera.ray(u, v), &world, &mut rng)`.
- `src/main.rs:95-97` - `fn to_byte(channel: f64) -> u8` applies gamma 2 through `channel.clamp(0.0, 1.0).sqrt()` and stays private on this branch.
- `src/main.rs:118-121` - `fn main() -> io::Result<()>` calls `render(WIDTH, HEIGHT)` and writes the result with `write_ppm` to standard output.
- `src/main.rs:123-132` - the test module holds one test, `the_top_row_is_sky`, which calls `render(WIDTH, HEIGHT)` and asserts `pixels[0].z > pixels[0].x`.
- `src/camera.rs:31-36` - `pub fn ray(&self, u: f64, v: f64) -> Ray` takes viewport coordinates in `0..=1` from the lower left.
- `src/rng.rs:7-22` - `Rng::new(seed: u64)` and `pub fn next_f64(&mut self) -> f64` in `0..1`; the same seed gives the same sequence.
- `src/vec3.rs:5-83` - `Vec3` derives `Clone, Copy, Debug, PartialEq`; `impl Add for Vec3`, `impl Mul<f64> for Vec3` and `impl Div<f64> for Vec3` exist, and `Colour` is an alias for `Vec3`.
- `src/main.rs:54-77` - `scene()` holds the two diffuse spheres, the metal sphere and the glass sphere; unchanged by this phase.
- `docs/requirements.md:17-18` item 5 states that each pixel averages a configurable number of samples with a default of 16, jittered inside the pixel, with gamma 2 correction on output. `README.md` lists no options and no scene contents, so neither changes.
- Branch HEAD is `01abb33`; no A3 work exists in the tree.

**Read first (do not invent):**
- `src/main.rs` - whole file: the constants, `render`, `main`, `to_byte`, `write_ppm` and the test module.
- `src/rng.rs` - `Rng::new` and `next_f64`, the only random source.
- `src/camera.rs` - `Camera::ray(u, v)` and its `0..=1` viewport convention.
- `src/vec3.rs` - `Add for Vec3`, `Div<f64> for Vec3`, `PartialEq` and the `Colour` alias, which the averaging uses.
- `docs/requirements.md` items 5 and 6 - the behaviour this phase makes real.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/done/A1-diffuse-and-metal-materials.md` - the `SEED = 7` and one-generator contract.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md` - the interim-versus-merged boundary and the release-merge target.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - no dependency, reproducible seeded randomness, single-threaded, no `unsafe`.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image conditional gate.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the prose rules for the doc comment and the test name.

**Release merge boundary (not this phase):**
- Plan-a's branch keeps `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` and PPM on standard output. The shared design's `io::Result<Vec<Colour>>` signature, the row progress line, the one terminating newline, `pub(crate) to_byte`, plan-c's default constants and the adapted test calls belong to the release merge.
- This phase does not add plan-c's command line, PNG writer, `Settings`, `Format`, `parse_args`, `run` or `cli.rs` test. It does not import or copy a plan-c file.
- At the release merge, `src/main.rs` resolves to the target in the shared design. No other file conflicts.

**Build plan:**
1. `src/main.rs:25`, after `const MAX_BOUNCES: usize = 50;`, add:
   ```rust
   const SAMPLES: usize = 16;
   ```
   This is the default sample count the caller passes; the command line that exposes it is out of scope.
2. `src/main.rs:79-93` - change the doc comment and the signature `fn render(width: usize, height: usize) -> Vec<Colour>` to `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`, and replace the loop body with:
   ```rust
   /// Every pixel's colour, row by row from the top, averaged from `samples` rays jittered inside
   /// the pixel.
   fn render(width: usize, height: usize, samples: usize) -> Vec<Colour> {
       let world = scene();
       let camera = Camera::new(width as f64 / height as f64);
       let mut rng = Rng::new(SEED);
       let mut pixels = Vec::with_capacity(width * height);
       for row in (0..height).rev() {
           for column in 0..width {
               let mut colour = Colour::new(0.0, 0.0, 0.0);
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
   Each sample draws `next_f64()` twice for `(u, v)` and then shares the same generator with `ray_colour` and every material bounce. The pixel divides the accumulated colour by the sample count.
3. `src/main.rs:119` - change `let pixels = render(WIDTH, HEIGHT);` in `main` to `let pixels = render(WIDTH, HEIGHT, SAMPLES);`.
4. `src/main.rs:129` - in `the_top_row_is_sky`, change `let pixels = render(WIDTH, HEIGHT);` to `let pixels = render(WIDTH, HEIGHT, SAMPLES);`. The test's assertion is unchanged.
5. `src/main.rs:123-132`, test module - add one test after `the_top_row_is_sky`:
   ```rust
   #[test]
   fn rendering_twice_with_the_same_seed_gives_the_same_pixels() {
       let first = render(20, 10, 4);
       let second = render(20, 10, 4);
       assert_eq!(first, second);
   }
   ```
   This proves the jittered multi-sample path uses only the seeded `Rng` and no other randomness. Use a small image and four samples so the test stays fast. Do not add a third test.
6. Do not edit `src/vec3.rs`, `src/rng.rs`, `src/camera.rs`, `src/material.rs`, `src/hittable.rs`, `src/sphere.rs`, `src/ray.rs`, `docs/`, `README.md`, `Cargo.toml` or `Cargo.lock`. Do not create `src/png.rs` or `tests/cli.rs`.

**Callers / wiring to update:**
- `src/main.rs:119` - `main` gains the `SAMPLES` argument.
- `src/main.rs:129` - the existing test gains the `SAMPLES` argument.
- No other caller of `render` exists (`src/main.rs` holds its only definition and two call sites).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record. `SAMPLES` is a private code constant.
- Retained records and their named consumer/owner: none; the pixel buffer is an in-memory value consumed by `write_ppm`.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: `render` gains a `samples` parameter and the jitter/average loop, adds `const SAMPLES: usize = 16`, updates both call sites, and adds one determinism test.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded; render on one thread (domain invariants 1 and 3).
- Every random value, the jitter included, comes from the one `Rng::new(SEED)` created in `render`; no second generator and no other random source (domain invariant 2).
- Do not change `Camera`, the scene, the materials, `HitRecord`, `Sphere`, `ray_colour`, `MAX_BOUNCES`, `to_byte`, gamma or the PPM output.
- Do not add a command-line option, argument parsing, a progress line, an `io::Result` on `render`, sample validation, a zero-sample guard, a new module, a trait, a per-sample buffer, threading, a PNG writer or a `pub(crate)` visibility change.
- Do not import, copy or re-implement any plan-c symbol or file. The release merge owns the union `src/main.rs`.
- Do not rename or re-assert unrelated tests; adapt only the existing call site the new signature breaks.
- Comments and the test name state present behaviour and never mention a plan or a phase.

**Tests:**
- New (1 function, within the REPO-RULES §3a cap):
  - `src/main.rs` - `rendering_twice_with_the_same_seed_gives_the_same_pixels`: two `render(20, 10, 4)` calls return equal pixel vectors.
- Changed: `src/main.rs` - `the_top_row_is_sky` passes `SAMPLES` to `render`; its assertion is unchanged. Deleted: none. Budget: 1 added, 0 deleted.
- Fast gate: `~/.cargo/bin/cargo test`, then `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`. `cargo` is not on `PATH`; call it from `~/.cargo/bin`. No module-specific filter is worth a separate run for this single-module change.
- Conditional gates: rendered image - required, because the render loop and every pixel change. The agent renders `~/.cargo/bin/cargo run --release > /tmp/opencode/a3r.ppm`, opens the image and confirms the two diffuse spheres, the metal sphere and the glass sphere are intact, the sky and ground are intact, the silhouettes and horizon show intermediate tones instead of hard single-colour stair steps, and there are no black, striped or garbled pixels. Agent generation - not affected, not run.
- Slow gate (>2 minutes): none; a 200 by 100 image at 16 samples finishes well under two minutes in release.

**User test (acceptance):**
- **Executor:** not required.
- Not required - the determinism test and the agent-run rendered-image check prove acceptance. The image check is part of the rendered-image conditional gate above and is not delegated to the user.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (standard) are satisfied.
- [ ] `render` has signature `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` and averages `samples` rays jittered inside each pixel.
- [ ] Each sample takes `u` and `v` from `rng.next_f64()` inside the pixel cell, and one `Rng::new(SEED)` is shared across jitter and bounces.
- [ ] `main` calls `render(WIDTH, HEIGHT, SAMPLES)` and `SAMPLES` is 16.
- [ ] The scene, camera, materials, bounce loop, gamma, PPM output and `to_byte` visibility are unchanged.
- [ ] `render` returns `Vec<Colour>` with no plan-c `io::Result`, and `main` keeps its existing `fn main() -> io::Result<()>`.
- [ ] The branch has no plan-c symbol, no progress line, no command line and no PNG writer.
- [ ] `the_top_row_is_sky` passes unchanged except for its `render` argument, and the new determinism test passes; no unrelated test changed.
- [ ] The rendered image keeps all four spheres and the sky, shows smooth silhouettes, and has no black, striped or garbled pixels.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 1 added, 0 deleted test functions.
- [ ] `docs/requirements.md` item 5 is still accurate and no page or comment refers to a plan.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision, tested head SHA, command results, omitted conditional gates with reasons, test-budget line); separate user acceptance was not required.
- [ ] On passing evidence: compress this file into `done/A3r-samples-per-pixel-resolution.md` (frozen contract only) and flip the `full-plan.md` A3r row to `done`.
- [ ] The orchestrator records the held A3 row as satisfied by this phase and does not run A3 again, so the determinism test is added once. The release merge resolves `src/main.rs` to the shared design. This phase does not perform that merge.

**Exit:** every pixel on branch `plan-a` averages 16 jittered rays from the one seeded generator by default, the scene renders with smooth silhouettes, and the fast gate and rendered-image gate pass.
