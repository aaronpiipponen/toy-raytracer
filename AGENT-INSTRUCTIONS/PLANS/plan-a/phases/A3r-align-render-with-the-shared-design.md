## Phase A3r - Align render with the shared design

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`), A2 (`phases/done/A2-glass.md`), and the shared design in `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-coding-done.md`.
**Scope:** on branch `plan-a`, adopt the merged render signature `render(width, height, samples)`, average jittered samples per pixel through the one seeded generator with the pinned draw order, and keep gamma 2 in `to_byte`. Held phase A3 keeps its table row and is re-detailed after this phase lands. Textual conflicts at the release merge are outside this phase.
**Gate level:** full - the render signature is the cross-plan seam the shared design freezes, and a wrong draw order silently breaks reproducibility.
**Simplicity statement:** one generator, one sampling loop, and one averaging rule. No `Settings` type, no command line, no progress line, no new width or height constants, and no second sample-count default are added on this branch. Edge pixels jitter by the same formula as interior pixels, and `Camera::ray` extrapolates linearly outside the 0..=1 viewport range.

**Current state (verified):**
- `src/main.rs` on branch `plan-a` - `fn render(width: usize, height: usize) -> Vec<Colour>` seeds `let mut rng = Rng::new(SEED)` with `SEED = 7` before the row loop and pushes one `ray_colour(&camera.ray(u, v), &world, &mut rng)` per pixel, where `u = column as f64 / (width - 1) as f64` and `v = row as f64 / (height - 1) as f64`.
- `src/main.rs` on branch `plan-a` - `fn ray_colour(ray: &Ray, world: &dyn Hittable, rng: &mut Rng) -> Colour` follows scattered rays to `MAX_BOUNCES = 50` and consumes `rng` through `hit.material.scatter`.
- `src/main.rs` on branch `plan-a` - `fn to_byte(channel: f64) -> u8` already applies grammar by computing `(255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8`. Keep that formula byte for byte.
- `src/main.rs` on branch `plan-a` - the only `render` callers are `main` (`let pixels = render(WIDTH, HEIGHT)`, with `WIDTH = 200` and `HEIGHT = 100`) and the test `the_top_row_is_sky` (`render(WIDTH, HEIGHT)`).
- `src/rng.rs` - `Rng::new(seed: u64)`, `next_u64(&mut self) -> u64`, and `next_f64(&mut self) -> f64` returning a float in 0..1.
- `src/camera.rs` - `Camera::ray(&self, u: f64, v: f64) -> Ray`, with `u` and `v` in 0..=1 from the lower left in the documented domain and linear extrapolation outside that range.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-coding-done.md` points 1, 2 and 4 - the signature, the pinned draw order, and the gamma rule this phase lands.
- `src/main.rs` on branch `plan-a` - current `render`, `ray_colour`, `scene`, `to_byte`, `main`, and the `tests` module.
- `src/rng.rs` - `Rng::next_f64` is the jitter draw source. Do not add another generator or a time source.
- `docs/requirements.md` items 5 and 6 - each pixel averages a configurable number of samples jittered inside the pixel, gamma 2 applies on output, and all randomness comes from the seeded generator.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/full-plan.md` scoped A3 entry - the sample count seam the output plan consumes.

**Build plan:**
1. `src/main.rs`, `render` - change the signature from `fn render(width: usize, height: usize) -> Vec<Colour>` to `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`. Keep `let mut rng = Rng::new(SEED)` immediately after the camera construction and before the row loop, so one generator serves the whole render.
2. `src/main.rs`, `render` pixel loop - for each pixel, start `let mut colour = Colour::new(0.0, 0.0, 0.0)`. For each sample in `0..samples`, draw the two jitter offsets first, in this order: `ju = rng.next_f64() - 0.5` and `jv = rng.next_f64() - 0.5`. Build that sample ray as `camera.ray(column as f64 / (width - 1) as f64 + ju / (width - 1) as f64, row as f64 / (height - 1) as f64 + jv / (height - 1) as f64)`. Add `ray_colour(&ray, &world, &mut rng)` into `colour` so scattering draws follow the jitter draws for that sample. After the sample loop, push `colour / samples as f64`.
3. `src/main.rs`, `render` doc comment - extend the first line, "Every pixel's colour, row by row from the top", with the averaging and jitter facts, for example: "Each pixel averages `samples` rays jittered inside the pixel, sharing the one seeded generator." State no other contract.
4. `src/main.rs`, `main` - change the call to `render(WIDTH, HEIGHT, 16)`. The literal `16` is branch wiring for the stdout entry point only. Add no `SAMPLES` constant, no `Settings`, no parsing, and no progress output. The merged `main` at the release carries plan-c's `DEFAULT_SAMPLES` as the single default.
5. `src/main.rs`, `to_byte` - no edit. Confirm the sqrt formula and the clamp in the current text before finishing, and leave `write_ppm` calling `to_byte` three times per pixel as it does now.
6. `src/main.rs`, tests - adapt `the_top_row_is_sky` to `render(WIDTH, HEIGHT, 16)` with its assertion unchanged. Add the tests listed under Tests.
7. Docs - no page changes. `docs/requirements.md` item 5 already states the averaged jittered samples and gamma 2 output. `README.md` on this branch still describes stdout PPM output from `main`, which this phase does not change.

**Callers / wiring to update:**
- `src/main.rs`, `main` - `render(WIDTH, HEIGHT)` becomes `render(WIDTH, HEIGHT, 16)`.
- `src/main.rs`, test `the_top_row_is_sky` - `render(WIDTH, HEIGHT)` becomes `render(WIDTH, HEIGHT, 16)`.
- No other caller exists on branch `plan-a`. A grep for `render(` after the edit returns the definition, the `main` call, and test calls only.

**Config / schema / migrations:**
- None. No config key, file format, migration, or retained record is added. The sample count is a function parameter.
- Retained records and their named consumer/owner: none.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: three-argument `render` with jittered averaged sampling and the pinned draw order, `main` and test callers updated, doc comment extended.
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add `Settings`, command-line parsing, a progress line, a `SAMPLES` constant, or a new `WIDTH` or `HEIGHT` constant. The literal `16` in `main` is the only branch-local sample count.
- Do not seed a second generator, reseed per pixel, per row, or per sample, or draw jitter from any source other than the one `Rng`.
- Do not reorder draws. Per pixel and per sample, the two jitter draws precede every scattering draw of that sample. Rows run top to bottom through `(0..height).rev()` and columns left to right.
- Do not change the `u` and `v` centre mapping, `scene()`, `ray_colour`, `sky_colour`, `MAX_BOUNCES`, `SEED`, or the material scatter rules.
- Do not remove or alter gamma in `to_byte`. The formula stays `(255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8`.
- Do not make `to_byte` `pub(crate)` on this branch. Visibility in the merged tree is a release merge matter, owned by plan-c's PNG writer.
- Do not add a dependency, a thread, or `unsafe`. `Cargo.toml` stays dependency-free.
- Do not write plan history, phase ids, or the shared design file name into code comments or docs.

**Tests:**
- Adapted: `src/main.rs` tests, `the_top_row_is_sky` - call `render(WIDTH, HEIGHT, 16)`, assertion unchanged (top row pixel has `z > x`).
- New (2 of the 3 allowed): `src/main.rs` tests, `render_is_reproducible_for_the_same_options` - render a small size twice with the same arguments, for example `render(8, 4, 4)`, and assert the two `Vec<Colour>` values are equal.
- New: `src/main.rs` tests, `render_averages_the_requested_number_of_samples` - render the same small size with `samples = 1` and with `samples = 16` and assert at least one pixel differs, proving the count reaches the sampling loop.
- Deleted: none.
- Fast gate: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`, and `git diff --check` in the `plan-a` worktree.
- Conditional gates: rendered image, because the render loop changes. Run `cargo run --release > /tmp/opencode/render-a3r.ppm` in the `plan-a` worktree (this branch has no command line, so stdout PPM is its output path), then open the file and confirm it renders the material scene with smooth edges and no black or corrupted regions. The full gate level also requires invariant review of the diff before handoff.
- Slow gate (>2 minutes): none. The small test renders and the release render above are the only render executions.

**Acceptance test:**
- **Executor:** agent.
- Run the fast gate and the rendered-image gate listed under Tests. Expected results: every command passes, and the rendered PPM opens as the four-sphere material scene with antialiased edges.
- Run one small render twice through the test suite evidence for `render_is_reproducible_for_the_same_options`. Expected result: identical pixel vectors.

**Completion checklist (gate):**
- [ ] Gate level `full` requirements from `PLAN-PHASE-DETAILING.md` section 3a are satisfied, including the caller audit and invariant review named under Tests.
- [ ] `render(width, height, samples)` exists with the exact signature, and grep finds no two-argument `render` call left on this branch.
- [ ] One `Rng::new(SEED)` seeds the whole render, and the jitter draws precede the scattering draws for every sample.
- [ ] `to_byte` still applies the sqrt gamma formula unchanged.
- [ ] Named tests pass. Test budget respected (REPO-RULES section 3a, at most 3 new functions, 2 specified here). The receipt reports functions added and deleted.
- [ ] Fast gate and the rendered-image conditional gate pass. Slow gates: none.
- [ ] No docs page is stale or wrong after this change, and none is edited.
- [ ] Safety commit on branch `plan-a`.
- [ ] Revision-bound verification receipt exists.
- [ ] On passing evidence: compress this file into `phases/done/A3r-align-render-with-the-shared-design.md` (frozen contract only) and flip the `full-plan.md` status row for A3r to `done`. Held phase A3 returns to `planned` with its `Phase file` cell cleared at that point, by the coordinator protocol, and is re-detailed after this phase lands.

**Exit:** branch `plan-a` renders through `render(width, height, samples)` with jittered averaged samples from one seeded generator in the pinned draw order, gamma 2 in `to_byte`, and no other behavior change.
