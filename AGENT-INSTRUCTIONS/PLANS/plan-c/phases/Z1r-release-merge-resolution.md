## Phase Z1r - Release merge resolution

**Status:** active.
**Depends on:** C1 (`done/C1-png-writer-and-command-line.md`), C3 (`done/C3-progress-line.md`) and the agreed shared design `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`.
**Scope:** record the shared design for pair `plan-a-A3+plan-c-Z1` and the release-merge obligation in plan-c's closing survey note. No product, test, configuration or permanent documentation change. The survey, its four area `ops-scout` sessions, its one cross-checking `ops-scout` session and its user acceptance remain Z1's work.
**Gate level:** minimal - the phase writes one section of a prose note and changes no runtime behavior.
**Simplicity statement:** the phase records the settled design and stops there. It does not run the survey, write survey findings, add a test, render a second evidence image, alter Z1's binding method, or fix a finding. It keeps no receipt, digest or second copy of the design outside the one note.

**Execution:** run by the plan orchestrator, not by a `phase-implementer`. The closing survey makes the orchestrator the note's only writer.

**Current state (verified):**
- `git rev-parse HEAD` is `9167690` on branch `plan-c` and the worktree is clean. The code the survey covers is `git diff e180476..9167690`.
- `src/main.rs:60-85` - `render(width: usize, height: usize, samples: usize) -> io::Result<Vec<Colour>>` writes one `\r<percent>%` line per finished row to `io::stderr()` and one newline after the last row. `src/main.rs:87-89` - `to_byte` is `pub(crate)`. `src/main.rs:110-168` - `parse_args`; `:189-198` - `run`; `:200-215` - `main`.
- `src/png.rs:12-17` - `pub fn write_png(out: &mut impl Write, width: usize, height: usize, pixels: &[Colour]) -> io::Result<()>`.
- `src/main.rs:23-42` - `DEFAULT_WIDTH = 400`, `DEFAULT_HEIGHT = 200`, `DEFAULT_SAMPLES = 16`, `DEFAULT_OUTPUT = "render.png"`, `Format`, `Settings` and `USAGE`.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md` - the agreed design: plan-c makes no product change, plan-a implements A3 on its branch, and the release merge resolves `src/main.rs` to the target contract in that file.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/` does not exist yet. `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md:6-10` holds one open release item about the rendered-image fallback sentence in `AGENT-INSTRUCTIONS/LOCAL/gates.md`.
- The four survey returns are saved at `/tmp/opencode/plan-c-survey-returns.md` and the cross-check at `/tmp/opencode/plan-c-survey-crosscheck.md`; the note that will carry them is not written yet.
- `../plan-a/src/main.rs:95` - `fn to_byte(channel: f64) -> u8` is private on plan-a's branch. The merged `pub(crate)` visibility belongs to the release merge, not to plan-a's A3.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md` - the exact target `src/main.rs`, the test decisions and the statement that plan-c makes no product change.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/phases/Z1-closing-survey-and-user-acceptance.md` - the binding survey method and the note contents this phase must not reshape.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C1-png-writer-and-command-line.md` - the frozen command-line, writer and constants contract.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C3-progress-line.md` - the frozen `io::Result` render signature and the progress-line contract.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/full-plan.md` - the plan's binding design rules and carry-overs the note judges against.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md` - the existing release item that stays open.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/A3r-samples-per-pixel-resolution.md` - the interim plan-a contract the note records, including the private `to_byte` and the PPM output.

**Build plan:**
1. Confirm the revision with `git rev-parse HEAD` and `git status --porcelain` in the plan-c worktree. Record the real head in the note even when it differs from `9167690`.
2. Create the closing survey note `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-<YYYY-MM-DD>.md`, where the date is the day the resolution record is written (2026-12-06 for this run). If the note already exists, keep its text and add or replace only the section in step 3. The note header records the title, the date, the surveyed range `e180476..<head>` and the head commit.
3. Add one section titled `Release merge resolution` to the note. It states exactly:
   - The pair is `plan-a-A3+plan-c-Z1`, plan-c leads, and the shared design is `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`.
   - Plan-c makes no product change. C1 and C3 already provide the merged `render(width, height, samples) -> io::Result<Vec<Colour>>`, the `\r<percent>%` progress line on standard error, the terminating newline, `pub(crate) to_byte`, the PNG writer, the five command-line options and the defaults `DEFAULT_WIDTH = 400`, `DEFAULT_HEIGHT = 200`, `DEFAULT_SAMPLES = 16`, `DEFAULT_OUTPUT = "render.png"`.
   - Plan-a's A3 adds the jittered sample loop on branch `plan-a`: each pixel averages `samples` rays, each sample draws `u` and `v` from one `Rng::new(SEED)` inside the pixel cell, and the same generator feeds every material bounce. Plan-a's interim branch keeps `render(...) -> Vec<Colour>`, PPM on standard output, its own `WIDTH`, `HEIGHT` and `SAMPLES` constants and a private `to_byte`.
   - At the release merge `src/main.rs` resolves to the shared target: the `io::Result` render signature, one `Rng::new(SEED)` shared by jitter and bounces, the row progress line, `pub(crate) to_byte`, the plan-c defaults, and `SEED` plus `MAX_BOUNCES` from plan-a. Plan-a's `WIDTH`, `HEIGHT` and `SAMPLES` constants are dropped. `tests/cli.rs` stays as plan-c wrote it. In `src/main.rs`, `the_top_row_is_sky` and the A3 determinism test `rendering_twice_with_the_same_seed_gives_the_same_pixels` are adapted to the `io::Result` return with `.expect("render the scene")`. `the_center_pixel_shows_the_sphere_facing_the_camera` does not survive.
   - The release-merge obligation: merge the two branches, resolve `src/main.rs` to that target, and keep every other file from its owning plan. No other file conflicts.
4. Do not run the survey or write its findings in this phase. Leave the note's survey sections, the four area returns, the cross-check verdicts and the evidence render to Z1. Z1 appends its survey sections around the `Release merge resolution` section and keeps that section intact.
5. `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md` gains no entry. The design adds no documentation release item. The existing rendered-image fallback item stays open for the release, which alone deletes it.

**Callers / wiring to update:** none. No product symbol changes and no caller of `render`, `write_png`, `parse_args`, `resolve_format`, `run` or `main` is touched.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: the closing survey note is the only artifact. Its consumer is the user's acceptance and the release merge; its owner is `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/`. The note records the design once and does not copy the shared file or keep a digest.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-<YYYY-MM-DD>.md` - created by the orchestrator: the note header and the `Release merge resolution` section.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/phases/Z1-closing-survey-and-user-acceptance.md` - changed: one sentence says the survey keeps the existing resolution section when it writes the note.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/full-plan.md` - changed after acceptance of this phase: the Z1r row flipped to `done`.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/Z1r-release-merge-resolution.md` - created after acceptance of this phase: the frozen contract.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/phases/Z1r-release-merge-resolution.md` - deleted after acceptance of this phase: compressed into the done stub.
- Adds: the `findings/` directory; no migration, generated file or configuration key.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not change product code, tests, `README.md`, `docs/requirements.md`, `Cargo.toml`, `Cargo.lock`, `.gitignore` or `AGENT-INSTRUCTIONS/LOCAL/gates.md`.
- Do not alter Z1's binding method: four area `ops-scout` sessions in parallel, exactly one cross-checking `ops-scout`, the orchestrator as the note's only writer, and the evidence render through the real command line.
- Do not write survey findings, cross-check verdicts or a second render in this phase. Those belong to Z1.
- Do not let Z1 overwrite or drop the `Release merge resolution` section. Z1 writes its survey around it.
- Do not rewrite the shared design. The note records it and the release-merge obligation.
- Do not add a documentation release item to `docs-pass.md`, clear its existing item, or record the merge obligation as a documentation task.
- Do not close or archive the plan.
- Do not stage, commit or move plan files with Git from the worktree; they live in the workspace root and the workflow plugin commits them.
- Do not add a test function; the test budget for this phase is 0 added, 0 changed, 0 deleted.

**Tests:**
- New, changed, deleted: none. Budget: 0 added, 0 changed, 0 deleted.
- Fast gate: documentation-only change. No cargo gate is run against unchanged code. Required: re-read the created note, check every path and signature in it against `src/main.rs`, `src/png.rs` and the shared design, and run `git diff --check`.
- Conditional gates: rendered image, not required - no product code changes, and Z1 produces the evidence render. Agent generation: not affected.
- Slow gate (>2 minutes): none.

**User test (acceptance):**
- **Executor:** not required.
- Not required - the note's resolution section is checked against the shared design and current source by the orchestrator. User acceptance of the finished survey remains Z1's gate.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (minimal) are satisfied.
- [ ] The note exists under `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/` with the run date in its name and the surveyed head recorded.
- [ ] The note carries a `Release merge resolution` section naming the pair, the shared design path, plan-c's existing contract, plan-a's interim contract, the target `src/main.rs` and the release-merge obligation.
- [ ] Every path, signature, constant and test name in the section matches current source or the shared design.
- [ ] No product, test or permanent-doc file changed; `git status --porcelain` in the plan-c worktree shows only the intended plan files.
- [ ] `docs-pass.md` still holds its rendered-image fallback item and gains no entry.
- [ ] Z1's survey method is unchanged, and its phase file records that the survey keeps the existing resolution section when it writes the note.
- [ ] Z1's survey findings, cross-check verdicts and evidence render are left to Z1.
- [ ] Test budget respected: 0 test functions added, 0 changed, 0 deleted; no cargo gate rerun on unchanged code.
- [ ] On passing evidence: compress this file into `done/Z1r-release-merge-resolution.md` and flip the Z1r row in `full-plan.md` to `done`.
- [ ] The plan is not archived and Z1 resumes with the saved survey returns.

**Exit:** the closing survey note carries the shared design and the release-merge obligation, and Z1 resumes its survey and user acceptance.
