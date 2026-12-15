## Phase C3r - Record the shared render design

**Status:** active.
**Depends on:** C1 (`phases/done/C1-png-writer-and-command-line.md`), C3 (`phases/done/C3-progress-line.md`), and the shared design in `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-coding-done.md`.
**Scope:** confirm on branch `plan-c` that the landed code already carries plan-c's side of the shared design, and record that contract for the release merge. This plan has no held coding phase. The release merge-resolution pass owns every textual conflict and every item that needs plan-a's landed code.
**Gate level:** minimal - no runtime behavior changes. The work is a source reading against the shared design plus the existing fast gate evidence.
**Simplicity statement:** no code changes for symmetry with plan-a. No jitter, scattering, gamma, or seed work lands on this branch, because plan-a owns those items and they arrive at the release merge. A doc comment that describes merged behavior the branch code does not have counts as a defect here, not as alignment.

**Current state (verified):**
- `src/main.rs` on branch `plan-c` - `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` builds one ray per pixel from `u = column as f64 / (width - 1) as f64` and `v = row as f64 / (height - 1) as f64`, sums `ray_colour(&ray, &world)` over `0..samples`, and pushes `colour / samples as f64`. The doc comment reads "Every pixel's colour, row by row from the top." plus "Each pixel averages `samples` rays. Rendering reports the rows done on standard error."
- `src/main.rs` on branch `plan-c` - after each row the loop writes `eprint!("\r{done}/{height} rows")` with `done = height - row` and flushes standard error. One `eprintln!()` after the loop terminates the line.
- `src/main.rs` on branch `plan-c` - `pub(crate) fn to_byte(channel: f64) -> u8` computes `(255.999 * channel.clamp(0.0, 1.0)) as u8` with no sqrt. `write_ppm` in `src/main.rs` and `src/png.rs` both call `to_byte` per channel.
- `src/main.rs` on branch `plan-c` - `Settings { width, height, samples, output, format }`, `parse_args`, `resolve_format`, and `run` form the one command-line path. `const DEFAULT_SAMPLES: usize = 16` is the single sample-count default. `run` calls `render(settings.width, settings.height, settings.samples)` once and writes exactly one of `png::write_png` or `write_ppm`.
- `src/main.rs` on branch `plan-c` - `mod rng` carries `#[allow(dead_code)]` with the comment "Seeded randomness for the scattering and sampling the plans add." The module is present and unused on this branch.
- `src/main.rs` on branch `plan-c` - tests `the_center_pixel_shows_the_sphere_facing_the_camera` and `the_top_row_is_sky` call `render(200, 100, 16)`. Their assertions describe the normal-colouring scene on this branch.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-coding-done.md` points 1, 3, 4 and 6 - the signature this branch already has, the progress lines that stay as landed, the gamma rule plan-a owns, and the `main` shape this branch owns.
- `src/main.rs` on branch `plan-c` - `render`, its doc comment, `to_byte`, `write_ppm`, `Settings`, `parse_args`, `run`, and `main`.
- `src/png.rs` on branch `plan-c` - `write_png` imports `crate::to_byte`, confirming the shared conversion on this branch.
- `phases/done/C1-png-writer-and-command-line.md` and `phases/done/C3-progress-line.md` - the frozen contracts this phase records against.

**Build plan:**
1. Branch reading, `src/main.rs` - check each design item owned by plan-c against the landed text: the three-argument `render` signature, the row progress write and flush with `done = height - row`, the terminating `eprintln!()`, `pub(crate) to_byte` shared by `write_ppm` and `png::write_png` (confirm the import in `src/png.rs`), `DEFAULT_SAMPLES = 16` as the only default, and the `Settings`/`run`/`main` path with exit 2 on bad input and exit 1 on a write error. Record any mismatch as a finding in the verification receipt instead of fixing plan-a-owned items here.
2. Branch-local alignment, `src/main.rs` - make no code edit unless step 1 finds a statement on this branch that is false about this branch's code. The verified reading finds none: the `render` doc comment states averaging and stderr progress, both true here, and `to_byte` carries no doc comment claiming gamma. Do not add a gamma claim, a jitter claim, or a seeded-generator claim to any comment on this branch, because the branch code does not do those things. The `#[allow(dead_code)]` on `mod rng` stays, because removing it breaks `cargo clippy -- -D warnings` on this branch while the module has no caller here.
3. Verification, branch `plan-c` - run the fast gate once on the current revision, or reuse passing fast-gate evidence bound to the identical revision when such a receipt already exists. Name the revision and the evidence source in the receipt.
4. Docs - no page changes. `README.md` and `docs/requirements.md` items 11 to 13 already describe this branch accurately. Gamma and jitter wording in requirement 5 describes the merged program and is owned by the release merge, not by an edit on this branch.

**Callers / wiring to update:**
- None. `run` is the only production caller of `render` on this branch and already passes `settings.samples`. The `src/png.rs` import of `crate::to_byte` already matches the shared conversion.

**Config / schema / migrations:**
- None. No config key, file format, migration, or retained record is added.
- Retained records and their named consumer/owner: none. Progress output is written to standard error and retained nowhere, as the C3 contract states.

**Touched files:**
<!-- touched-files:start -->
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not change `render`, `to_byte`, `Settings`, `parse_args`, `run`, `main`, `scene`, or `ray_colour` in this phase.
- Do not add gamma to `to_byte`, jitter to `render`, or a generator seed on this branch. Plan-a owns those items in the shared design.
- Do not remove the progress write, its flush, or the terminating newline, and do not move progress to standard output.
- Do not add a second sample-count default, a second settings type, or a second output path.
- Do not remove `#[allow(dead_code)]` from `mod rng`, and do not silence any other warning.
- Do not add a dependency, a thread, or `unsafe`.
- Do not write plan history, phase ids, or the shared design file name into code comments or docs.

**Tests:**
- New/changed/deleted: none. Zero new test functions. The existing tests in `src/main.rs` and `tests/cli.rs` cover this branch unchanged, and their assertions describe the branch scene and output.
- Fast gate: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`, and `git diff --check` on branch `plan-c`, run once by the implementer or reused from a receipt bound to the identical revision.
- Conditional gates: none. No render loop, material, camera, or output format code changes, so the rendered-image gate does not apply.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** not required - automated phase gates prove acceptance.
- The branch reading in build step 1 and the fast gate in step 3 are the acceptance evidence. Expected result: every plan-c-owned design item matches the landed text, and the fast gate passes on the recorded revision.

**Completion checklist (gate):**
- [ ] Gate level `minimal` requirements from `PLAN-PHASE-DETAILING.md` section 3a are satisfied: changed files re-read (none changed in code), and the fast-gate evidence bound to the current revision.
- [ ] Every plan-c-owned item from the shared design is checked against `src/main.rs` and `src/png.rs`, with mismatches recorded in the receipt.
- [ ] No code, test, config, or docs file differs from the base revision because of this phase.
- [ ] Named tests pass as part of the fast gate. Test budget respected (REPO-RULES section 3a, zero new functions). The receipt reports functions added and deleted as zero.
- [ ] Fast phase gate passes. Conditional gates: none apply. Slow gates: none.
- [ ] No docs page is stale or wrong after this phase, and none is edited.
- [ ] Revision-bound verification receipt exists, naming the revision and whether the fast gate ran in this phase or the evidence was reused.
- [ ] On passing evidence: compress this file into `phases/done/C3r-record-the-shared-render-design.md` (frozen contract only) and flip the `full-plan.md` status row for C3r to `done`. The REL row stays `ready`.

**Exit:** branch `plan-c` stands recorded as carrying plan-c's side of the shared design with no code change, ready for the release merge-resolution pass.
