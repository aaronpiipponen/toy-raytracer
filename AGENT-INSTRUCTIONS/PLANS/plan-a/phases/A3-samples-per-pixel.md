## Phase A3 - Samples per pixel

**Status:** active.
**Depends on:** A1 and A2 (done contracts in `phases/done/`).
**Scope:** `render` in `src/main.rs` takes a sample count. Each pixel averages that many jittered
rays drawn through the one seeded generator `render` creates, and `main` passes the default of
16 from a new constant. Nothing else changes: the scene, materials, camera, bounce loop and
output stay as A2 left them, and no command line appears in this phase.
**Gate level:** standard - bounded runtime behaviour in one function; targeted render tests plus
the fast gate and the rendered-image conditional gate are enough.
**Simplicity statement:** this phase handles only the averaging seam inside `render`. It does not
parse `--samples` (the output plan's command line consumes this seam later), does not validate
the sample count, does not reseed per pixel or per sample, and adds no adaptive sampling,
progress output or second render path. Callers pass a count of at least 1.

**Current state (verified):**
- `src/main.rs:77` - `fn render(width: usize, height: usize) -> Vec<Colour>`; its only callers are
  `src/main.rs:116` (`main`) and `src/main.rs:126` (the sky test).
- `src/main.rs:80-88` - one `Rng::new(SEED)` per render; rows run `(0..height).rev()`, columns
  ascending; `u = column / (width - 1)`, `v = row / (height - 1)`; exactly one
  `ray_colour(&camera.ray(u, v), &world, &mut rng)` per pixel.
- `src/main.rs:22-25` - `WIDTH` 200, `HEIGHT` 100, `SEED` 7, `MAX_BOUNCES` 50. No samples
  constant, CLI, environment or config read exists anywhere in `src/`.
- `src/main.rs:28` - `ray_colour(ray, world, rng)` is the sole per-sample path and draws scatter
  randomness from the shared generator; jitter draws come from the same generator before it.
- `src/camera.rs:31` - `Camera::ray(u, v)` builds the ray through viewport point `(u, v)`, both
  in 0..=1, and does not clamp. `src/rng.rs:20-22` - `next_f64` returns a value in 0..1.
- `src/vec3.rs:40-45,75-80` - `Add` and `Div<f64>` exist for `Vec3` (and `Colour` is a `Vec3`
  alias at `src/vec3.rs:83`); there is no `AddAssign`, so accumulate with `colour = colour + ...`.
- `src/main.rs:92-94` - gamma 2 is applied by `to_byte` at write time, after `render` returns
  linear colours, so averaging happens on linear `ray_colour` results inside `render`.
- `src/main.rs:124-128` - test `the_top_row_is_sky` calls `render(WIDTH, HEIGHT)` and asserts
  `pixels[0].z > pixels[0].x`.
- `docs/requirements.md:17-19` - each pixel averages a configurable number of samples (default
  16), jittered inside the pixel, with gamma 2 on output, all randomness from the seeded
  generator.

**Read first (do not invent):**
- `src/main.rs` - the loop, both `render` callers, the sky test, and `to_byte`.
- `src/camera.rs:31` and `src/rng.rs:20` - the ray constructor and the float draw jitter uses.
- `src/vec3.rs` - `Add` and `Div<f64>`; write the scalar division after the colour.
- `docs/requirements.md` item 5 and `AGENT-INSTRUCTIONS/LOCAL/gates.md`.

**Build plan:**
1. `src/main.rs` constants - add beside `MAX_BOUNCES` (line 25):
   `const SAMPLES_PER_PIXEL: usize = 16;`
2. `src/main.rs:77`, `render` - before:
   `fn render(width: usize, height: usize) -> Vec<Colour>`
   after:
   `fn render(width: usize, height: usize, samples_per_pixel: usize) -> Vec<Colour>`
   Body, replacing lines 82-88 only (the `Rng::new(SEED)` at line 80 stays the one generator for
   the whole render):
   ```rust
   for row in (0..height).rev() {
       for column in 0..width {
           let mut colour = Colour::new(0.0, 0.0, 0.0);
           for _ in 0..samples_per_pixel {
               let u = (column as f64 + rng.next_f64()) / width as f64;
               let v = (row as f64 + rng.next_f64()) / height as f64;
               colour = colour + ray_colour(&camera.ray(u, v), &world, &mut rng);
           }
           pixels.push(colour / samples_per_pixel as f64);
       }
   }
   ```
   Jitter is inside the pixel cell: `u` lies in `[column / width, (column + 1) / width)` and
   `v` likewise, so `Camera::ray` receives values in 0..=1. Draw order is fixed and part of the
   contract: rows descending, columns ascending, samples in order, and within a sample the
   `u` draw, then the `v` draw, then `ray_colour` and its scatter draws.
3. `src/main.rs:116`, `main` - `render(WIDTH, HEIGHT)` becomes
   `render(WIDTH, HEIGHT, SAMPLES_PER_PIXEL)`. No other edit to `main`, `write_ppm` or `to_byte`.
4. Tests and docs - see the Tests section. No `docs/` page changes: `docs/requirements.md` item 5
   already states this behaviour and `README.md` stays accurate. The repository map in
   `AGENT-INSTRUCTIONS/LOCAL/project.md` does not name `render`'s signature and stays accurate.

**Callers / wiring to update:**
- `src/main.rs:116` in `main` - passes `SAMPLES_PER_PIXEL`.
- `src/main.rs:126` in `the_top_row_is_sky` - adapted as specified in Tests.
- No other caller of `render` exists (grep `src/` before editing).

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or CLI option. The count 16 lives in the
  `SAMPLES_PER_PIXEL` constant; the output plan's `--samples` option reads this seam later.
- Retained records and their named consumer/owner: none. Nothing is logged, stored or hashed.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: `SAMPLES_PER_PIXEL` constant; `render` takes a sample count and averages jittered samples per pixel over the one seeded generator; both callers updated; sky test adapted to a small render and two new render tests
- Adds: nothing (no dependency, config key, migration or generated file)
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No dependency in `Cargo.toml`; standard library only. Single-threaded, no `unsafe`.
- All randomness, jitter included, comes from the one `Rng::new(SEED)` in `render`. Do not
  reseed per pixel, per sample or per row, and do not add a second generator.
- Do not validate or clamp `samples_per_pixel`; callers pass at least 1. Do not clamp the
  jittered `u` or `v`: the cell formula already keeps them in 0..=1.
- Do not average after gamma: accumulation and division happen on linear colours inside
  `render`, before `to_byte` applies gamma 2 at write time.
- Do not touch the scene, the materials, `ray_colour`, `sky_colour`, the camera, `write_ppm`
  or `to_byte`, and do not add a `--samples` option or any other CLI parsing.
- Permanent code comments and docs never mention a plan or phase.

**Tests:**
- Adapted (not new): `the_top_row_is_sky` in `src/main.rs` - render a small image instead of the
  full one so the test stays fast at up to 16 samples per pixel:
  `let pixels = render(8, 4, SAMPLES_PER_PIXEL);` and keep the existing assertion unchanged.
- New (2 functions, within the REPO-RULES §3a cap) in `src/main.rs` `mod tests`, each rendering
  only a few pixels:
  - `a_multi_sample_render_is_reproducible`: `render(3, 2, 4)` called twice returns equal
    `Vec<Colour>` (`assert_eq!` on the two vectors), proving the jitter and scatter draws flow
    from the one seeded generator.
  - `more_samples_change_a_pixel`: `render(3, 2, 1)` and `render(3, 2, 4)` return vectors that
    are not equal (`assert_ne!`), proving the sample count reaches the per-pixel rays instead
    of rendering one ray per pixel regardless.
- Changed/deleted: none beyond the adapted sky test. The material, sphere and rng tests stay
  as they are.
- Fast gate: `~/.cargo/bin/cargo test`, then `~/.cargo/bin/cargo build`,
  `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`,
  `git diff --check`.
- Conditional gates: rendered image - required, because the render loop changed; agent
  generation - not affected, not run.
- Slow gate (>2 minutes): none. The full 200x100 render at 16 samples finishes in seconds in
  release mode; render small sizes in tests.

**Acceptance test:**
- **Executor:** agent.
- Rendered image:
  1. `~/.cargo/bin/cargo run --release > /tmp/opencode/a3.ppm`, convert to PNG with the
     throwaway stdlib script at `/tmp/opencode/ppm2png.py` built for A1 (never committed), and
     open `/tmp/opencode/a3.png` with the file-read image viewer. If that script or viewer is
     unavailable, say so and report the failure instead of claiming the image looks right.
  2. Expected picture: the A2 scene (matte centre sphere, metal sphere, glass sphere at the
     left, ground) with smooth edges and no visible per-pixel noise grain on the diffuse
     spheres or the ground, where the single-sample A2 render showed grain.
  3. Run the render twice and require `cmp` of the two PPM files to print nothing: jitter
     draws from the seeded generator, so the bytes stay reproducible at 16 samples.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `render` takes `samples_per_pixel`; each pixel averages that many rays jittered inside
  its cell through `Camera::ray`, drawn in the specified order from the one seeded generator.
- [ ] `main` passes `SAMPLES_PER_PIXEL` (16) and no CLI option exists yet.
- [ ] Averaging happens on linear colours; `to_byte` gamma 2 is untouched.
- [ ] `Cargo.toml` still has no dependency and `src/` has no `unsafe`.
- [ ] Named tests pass; the fast gate and the rendered-image conditional gate pass, with two
  renders byte-identical and smooth edges in the viewed image.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 2 test functions added, 1 adapted,
  none deleted.
- [ ] `docs/requirements.md` and `README.md` stay accurate with no wording change; no page or
  comment refers to a plan.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists (base revision plus tested head SHA, command
  results, omitted conditional gates with reasons, test-budget line).
- [ ] On passing evidence: compress this file into `phases/done/A3-samples-per-pixel.md` (frozen
  contract only) and flip the `full-plan.md` A3 row to `done`.

**Exit:** each pixel averages the default 16 jittered samples through the one seeded generator,
the rendered image is reproducible byte for byte with smooth edges, and every A2 behaviour and
gate stays green.
