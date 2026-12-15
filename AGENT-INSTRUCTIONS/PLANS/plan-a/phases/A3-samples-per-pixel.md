## Phase A3 - Samples per pixel

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`), A3r (`phases/done/A3r-align-render-with-the-shared-design.md`).
**Scope:** confirm on branch `plan-a` that `render` meets the scoped A3 entry in `full-plan.md`: a sample count parameter, each pixel averaging that many jittered rays through one seeded generator, and 16 as the entry point count. The shared render shape in the A3r frozen contract is the design under confirmation. Command-line parsing, progress output, and file output for `--samples` belong to the output plan and receive no work here.
**Gate level:** standard - the sampling behavior is user-visible in the rendered image and bounded to `src/main.rs`, with no security or data-access change.
**Simplicity statement:** this phase adds no code path, constant, or test. One generator, one sampling loop, and one averaging rule serve every pixel. A mismatch between the code and the A3r contract stops the phase as a blocker instead of receiving a second sampling path or a defensive guard.

**Current state (verified):**
- `src/main.rs` - `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` at line 79 creates `let mut rng = Rng::new(SEED)` at line 82, before the row loop, with `SEED = 7` at line 24.
- `src/main.rs` - the sample loop at lines 87 to 95 draws `ju = rng.next_f64() - 0.5`, then `jv = rng.next_f64() - 0.5`, builds the ray at lines 90 to 93 from the centre mapping plus `ju / (width - 1)` and `jv / (height - 1)`, and adds `ray_colour(&ray, &world, &mut rng)` into the pixel colour.
- `src/main.rs` - line 96 pushes `colour / samples as f64` per pixel. Rows run top to bottom through `(0..height).rev()` and columns run left to right.
- `src/main.rs` - `main` at line 126 calls `render(WIDTH, HEIGHT, 16)`. No `SAMPLES` constant, `Settings` type, or parsing code exists in the file.
- `src/main.rs` - `to_byte` at lines 102 to 104 applies gamma 2 through `(255.999 * channel.clamp(0.0, 1.0).sqrt()) as u8`, and `write_ppm` calls it three times per pixel.
- `src/main.rs` - the tests module holds `the_top_row_is_sky` (line 135), `render_is_reproducible_for_the_same_options` (line 141), and `render_averages_the_requested_number_of_samples` (line 146), each calling the three-argument `render`.
- `src/rng.rs` - `Rng::next_f64` returns a float in 0..1 and supplies both jitter draws and, through `ray_colour`, the scattering draws.
- `docs/requirements.md` item 5 states the averaged jittered samples with a default of 16 and gamma 2 on output. Item 6 states the fixed-seed generator rule. `README.md` describes stdout PPM output, which matches `main` on this branch.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/plan-a/full-plan.md` scoped A3 entry and binding design rules - the sample count seam and the one-seeded-generator rule.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/done/A3r-align-render-with-the-shared-design.md` - the frozen contract for the signature, draw order, averaging, entry point count, and gamma.
- `src/main.rs` - `render`, `ray_colour`, `to_byte`, `write_ppm`, `main`, and the `tests` module.
- `src/rng.rs` - `Rng::new` and `Rng::next_f64`.
- `docs/requirements.md` items 5 and 6 - the requirements this confirmation covers.

**Build plan:**
1. `src/main.rs`, `render` - verify-only. Confirm the signature at line 79, the single `Rng::new(SEED)` at line 82 before the row loop, the `ju` draw before the `jv` draw at lines 88 and 89, the jittered ray construction at lines 90 to 93, the `ray_colour` addition at line 94, and the division by `samples` at line 96. Make no edit when each fact matches this list.
2. `src/main.rs`, `main` - verify-only. Confirm line 126 reads `render(WIDTH, HEIGHT, 16)` and that no `SAMPLES` constant, `Settings` type, argument parsing, or progress output exists in the file. Make no edit when each fact matches.
3. `src/main.rs`, tests - verify-only. Confirm the three named tests exist with the calls and assertions listed under Current state. Make no edit when each test matches.
4. `src/main.rs`, `to_byte` and `write_ppm` - verify-only. Confirm the sqrt gamma formula at line 103 and the three `to_byte` calls per pixel in `write_ppm`. Make no edit when each fact matches.
5. Docs - verify-only. Confirm `docs/requirements.md` items 5 and 6 and the `README.md` run example match the code. Edit no docs page in this phase.
6. Any mismatch found in steps 1 to 5 is a blocker. Report the exact file and line that disagrees and change no code.

**Callers / wiring to update:**
- None. The callers are `main` at `src/main.rs:126` and the three tests at `src/main.rs:136`, `src/main.rs:142`, and `src/main.rs:147` to `src/main.rs:149`. A grep for `render(` returns the definition, the `main` call, and test calls only.

**Config / schema / migrations:**
- None. No config key, file format, migration, or retained record is added. The sample count is a function parameter with the literal `16` at the entry point.
- Retained records and their named consumer/owner: none.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - verified only: `render`, `main`, `to_byte`, `write_ppm`, and the three tests confirmed against the A3r contract, with no edit expected.
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not edit `src/main.rs` when the verification in the build plan matches. A discrepancy is reported as a blocker with its file and line.
- Do not add a `SAMPLES` constant, a `Settings` type, command-line parsing, a progress line, or a second sample-count default.
- Do not seed a second generator, reseed per pixel, row, or sample, or draw jitter from a source other than the one `Rng`.
- Do not reorder the jitter draws or move them after the scattering draws of a sample.
- Do not change `scene`, `ray_colour`, `sky_colour`, `MAX_BOUNCES`, `SEED`, the material scatter rules, or the gamma formula in `to_byte`.
- Do not add a dependency, a thread, or `unsafe`. `Cargo.toml` gains no dependency.
- Do not write plan history, phase ids, or the shared design file name into code comments or docs.

**Tests:**
- Adapted: none. New: none. Deleted: none. The three tests in `src/main.rs` cover the sky row, reproducibility for the same options, and the sample count reaching the sampling loop.
- Fast gate: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`, and `git diff --check` in the `plan-a` worktree.
- Conditional gates: rendered image, because the render loop is the subject of the confirmation. Run `cargo run --release > /tmp/opencode/render-a3.ppm` in the `plan-a` worktree, then open the file and confirm the four-sphere material scene with smooth edges and no black or corrupted regions.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- Run the fast gate and the rendered-image gate listed under Tests. Expected results: every command passes, and the rendered PPM opens as the four-sphere material scene with antialiased edges.
- Confirm each fact in build steps 1 to 5 against the cited lines. Expected result: every fact matches, and `git diff` shows no code change.

**Completion checklist (gate):**
- [ ] Gate level `standard` requirements from `PLAN-PHASE-DETAILING.md` section 3a are satisfied.
- [ ] `render(width, height, samples)` matches the A3r frozen contract at each cited line, and grep finds no two-argument `render` call.
- [ ] One `Rng::new(SEED)` serves the whole render, with the jitter draws preceding the scattering draws for every sample.
- [ ] `main` passes the literal `16` as the sample count, and `to_byte` retains the sqrt gamma formula.
- [ ] Named tests pass with zero test functions added, adapted, or deleted. The receipt reports the counts.
- [ ] Fast gate and the rendered-image conditional gate pass. Slow gates: none.
- [ ] No docs page is stale or wrong after this confirmation, and none is edited.
- [ ] Safety commit on branch `plan-a` when a file changed. A confirmation with no file change records the tested head as the receipt revision.
- [ ] Revision-bound verification receipt exists.
- [ ] On passing evidence: compress this file into `phases/done/A3-samples-per-pixel.md` (frozen contract only) and flip the `full-plan.md` status row for A3 to `done`.

**Exit:** branch `plan-a` carries a confirmed three-argument `render` that averages jittered samples from one seeded generator in the pinned draw order, with 16 samples at the entry point and gamma 2 in `to_byte`.
