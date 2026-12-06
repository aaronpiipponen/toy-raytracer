## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** C1 and C3 (their frozen contracts in `done/`, and the whole plan-c diff).
**Scope:** the binding read-only closing survey of everything plan-c added or changed, a dated survey note in the plan's `findings/` directory, and the user's acceptance of the result. Nothing is fixed here. No product code, test, permanent documentation, configuration or plan-scoped-text change belongs to this phase beyond writing the note and doing this plan's own status bookkeeping after acceptance.
**Gate level:** minimal - the phase creates one prose note and one evidence render; it changes no product code, config, schema, migration or test.
**Simplicity statement:** the survey reports and does not fix. It runs the binding method exactly: one read-only `ops-scout` per survey area in parallel, then one independent read-only `ops-scout` cross-checking every finding, then the orchestrator writes one dated note. There is no per-area checker, no second cross-check round, no benchmark harness, no dashboard, no stored receipt or hash, no new test and no remediation inside this phase. A finding that needs a fix goes to the note and the user, and a defect needing a whole phase is named as such instead of being repaired here.

**Execution:** this phase is run by the plan orchestrator itself, not by a `phase-implementer`. The survey method makes the orchestrator the note's only writer, and the two child rounds are read-only `ops-scout` sessions, which only the orchestrator may start. Do not launch `phase_subagent`/`phase-implementer` for Z1.

**Current state (verified):**
- `git rev-parse HEAD` is `9167690` on branch `plan-c`; the worktree is clean. Plan-c's cumulative code diff is `git diff e180476..9167690`, which touches exactly `README.md`, `src/main.rs`, `src/png.rs` (new) and `tests/cli.rs` (new): 516 insertions, 15 deletions.
- `src/png.rs:12-17` - `pub fn write_png(out: &mut impl Write, width: usize, height: usize, pixels: &[Colour]) -> io::Result<()>`; private helpers `scanline_data` (36), `write_stored_blocks` (51), `write_chunk` (66), `crc32` (78) and `adler32` (94).
- `src/main.rs:60-85` - `render(width, height, samples) -> io::Result<Vec<Colour>>` writes the row share to `io::stderr()`; `:87-89` `to_byte`; `:91-108` `write_ppm`; `:110-168` `parse_args`; `:170-175` `parse_count`; `:177-187` `resolve_format`; `:189-198` `run`; `:200-215` `main`; `:217-233` the two unit tests. Constants and `Settings`/`Format` are at `:23-42`, `USAGE` at `:28`.
- `tests/cli.rs` - three binary tests: `writes_a_png_whose_pixels_match_the_ppm_render` (line 172), `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit` (217) and `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win` (233), plus the test-only helpers `ScratchDir`, `run`, `decode_png` and `read_ppm`.
- `README.md:6` - the run example is `cargo run --release -- --output image.png`.
- `docs/requirements.md:34-45` - requirements 11 to 13 state the PNG, the command line, and the progress line on standard error; requirement 14 at line 45 names the four cargo checks.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C1-png-writer-and-command-line.md` and `done/C3-progress-line.md` - the frozen contracts being surveyed. C1 records 3 added and 2 adapted test functions; C3 records 0 added, 2 changed, 0 deleted.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md` - one open release item: deleting the rendered-image fallback sentence in `AGENT-INSTRUCTIONS/LOCAL/gates.md`. It is not fixed here.
- The closing survey note `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-2026-12-06.md` exists with its header and the `Release merge resolution` section written by Z1r; its survey sections are not written yet. There is no earlier plan survey in this run to reuse as a base; the method and finding classes below come from `PLAN-AUTHORING-SCOPING.md` §3b.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/plan-c/full-plan.md` - top matter, the seven binding design rules, the carry-overs and the Z1 row; the survey judges against these plus the requirements.
- `AGENT-INSTRUCTIONS/PLANNING/PLAN-AUTHORING-SCOPING.md` §3b - the binding closing-survey and survey-method rules this phase follows exactly.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C1-png-writer-and-command-line.md` - the frozen command-line, writer, render and test contract.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C3-progress-line.md` - the frozen progress-line contract and its accepted test noise.
- `AGENT-INSTRUCTIONS/BUILDING/REPO-RULES.md` §0, §0b and §3a - the simplicity, minimal-records and test-budget rules the survey applies.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` §2 - the three hard invariants (no dependency, seeded reproducible rendering, single-threaded and no `unsafe`).
- `docs/requirements.md`, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the product behavior and the gates the note compares against; `gates.md` is read only.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md` - the release item that must stay open.

**Survey areas (one read-only `ops-scout` each, in parallel):**

1. **PNG writer** - `src/png.rs` in full, `src/main.rs` `to_byte` and the `Format::Png` arm of `run`, and `tests/cli.rs` `decode_png` and `writes_a_png_whose_pixels_match_the_ppm_render`. Judge requirement 11: signature, one `IHDR` (8-bit RGB, no interlace), one `IDAT` of stored deflate blocks of at most 65535 bytes, per-chunk CRC-32 and zlib Adler-32, filter byte 0 per scanline, no crate. Look for unnecessary complexity, duplication, dead code, and checks with no reader. Report out-of-scope observations with the evidence already held.
2. **Command line and settings** - `src/main.rs` constants, `Format`, `Settings`, `USAGE`, `parse_args`, `parse_count`, `resolve_format`, the PPM arm of `run`, `main`, and `tests/cli.rs` `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit` plus `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win`. Judge requirement 12 and design rules 3 and 5: the five options and defaults, explicit format wins, bad option/value/extension prints usage and exits non-zero, standard output clean, one writer, no second output path, no hardcoded policy or duplicate parse.
3. **Render loop and progress line** - `src/main.rs` `scene`, `ray_colour`, `render`, `run`, the two `mod tests` functions, and `src/rng.rs` only as read-only context for the seeded-randomness invariant. Judge requirements 5, 6, 13 and 14 where they touch this loop, design rules 4, 6 and 7, and the C3 frozen contract: one `\r<percent>%` write per row to standard error, one terminating newline, `io::Result` propagated, image bytes unchanged for identical options, no jitter added, single-threaded, no `unsafe`.
4. **Tests and documentation** - `tests/cli.rs` in full, the `mod tests` block in `src/main.rs`, `README.md`, `docs/requirements.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md` and `docs-pass.md`. Judge test necessity and bloat against REPO-RULES §3a (3 new functions across C1 plus the shared remediation cap, no test of private helpers, wording, cadence or exact bodies), whether any permanent doc is stale or wrong after plan-c, whether the README run example matches the real binary, and whether the plan's deferred `gates.md` line is honestly deferred rather than forgotten. Apply the adversarial-machinery check: name the production reader for every retained field or check, and flag byte maps, before/after snapshots, parametrization matrices and assertions on a test helper's own output.

**Build plan:**

1. Confirm the survey revision with `git rev-parse HEAD` and `git status --porcelain` in the plan-c worktree; record both in the note. The code under survey is `git diff e180476..<head>`; later plan-only bookkeeping edits do not change it. If HEAD differs from `9167690`, the note records the real head.
2. Dispatch the four `ops-scout` sessions from **Survey areas** above, one per area, in parallel, each read-only. Each prompt gives the area's files, the rules and requirements to judge, the requirement that a finding carries `file:line` evidence, that it reports out-of-scope observations without investigating beyond its area, that it may read any outside context it needs to judge its area, and that it must not be told to review only the diff. Save every return.
3. Dispatch ONE independent read-only `ops-scout` that receives all saved returns and cross-checks every finding, claim by claim, against the code and evidence, marking each confirmed or unconfirmed and why. No per-area checker and no second round.
4. Render the final evidence image through the real command line from the plan-c worktree, with cargo on `~/.cargo/bin` if it is not on `PATH`:
   `~/.cargo/bin/cargo run --release -- --output /tmp/opencode/survey-final.png > /tmp/opencode/survey-final.out 2> /tmp/opencode/survey-final.err`
   Confirm `survey-final.out` is empty, `survey-final.err` carries the `\r<percent>%` progress line and ends with a newline, and `/tmp/opencode/survey-final.png` opens at 400 by 200 as the sphere over the sky gradient. Compare the observed behavior against requirements 11 to 13.
5. The orchestrator writes the survey note under `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/`, named `closing-survey-<YYYY-MM-DD>.md`, where the date is the day the survey runs (the day this phase was detailed is 2026-12-06, so a survey that day writes `closing-survey-2026-12-06.md`). Write it from the saved returns and the render observation only. The note already carries the `Release merge resolution` section written by Z1r. Keep that section unchanged and write the survey sections around it. The note carries: the surveyed revision range and head; one section per finding with severity, `file:line`, evidence and whether the cross-check confirmed it; out-of-scope observations; unnecessary complexity, duplication, dead code and redundant checks or records; test bloat against REPO-RULES §3a; stale or wrong permanent docs; drift from the plan's binding design rules and the user's decisions; the rendered-image observation against requirements 11 to 13; and a user-review list for anything needing a phase of its own or a user-owned decision. No finding without a named risk or production reader.
6. Present the note and the rendered image to the user and ask for acceptance. Fix nothing: clear defects and drift go to the user from the note, and acceptance is the user's call.
7. After the user accepts: compress this file into `done/Z1-closing-survey-and-user-acceptance.md` (frozen contract only: the note path, the surveyed revision, the acceptance, and any finding the user asked to carry into the release) and flip the Z1 row in `full-plan.md` to `done` with its `Phase file` pointing at the stub. If the user does not accept, leave the row active and record the user's concerns in the note; the plan stays open. Never archive the plan here: closure belongs to the release, which also clears `docs-pass.md`.

**Callers / wiring to update:** none. No product symbol changes and no caller of `render`, `write_png`, `parse_args`, `resolve_format`, `run` or `main` is touched.

**Config / schema / migrations:**
- None.
- Retained records and their named consumer/owner: the survey note is the only artifact. Its consumer is the user's acceptance and closure decision; its owner is the plan folder `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/`. The render goes to `/tmp/opencode/` as scratch evidence and is not retained in the repository. No receipt, digest or manifest is kept.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-<YYYY-MM-DD>.md` - completed by the orchestrator: the dated closing-survey note, keeping the existing `Release merge resolution` section.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/full-plan.md` - changed after user acceptance: Z1 row flipped to `done` with its `Phase file` pointing at the stub.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/Z1-closing-survey-and-user-acceptance.md` - created after user acceptance: the frozen contract.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/phases/Z1-closing-survey-and-user-acceptance.md` - deleted after user acceptance: compressed into the `done/` stub.
- Adds: the `findings/` directory with the dated note; no migration, generated file or configuration key.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not change product code, tests, `README.md`, `docs/requirements.md`, `Cargo.toml`, `Cargo.lock`, `.gitignore` or `AGENT-INSTRUCTIONS/LOCAL/gates.md`. The phase is read-only apart from its own note and plan bookkeeping.
- Do not fix any finding in this phase, and do not start a remediation phase from inside it; findings go to the note and the user.
- Do not exceed or reshape the binding survey method: exactly four area scouts in parallel, exactly one cross-checking scout, and the orchestrator as the note's only writer. No per-area checker, no extra scout, no second cross-check round, no reviewer substituted for `ops-scout`.
- Do not narrow a scout prompt to the diff only; each scout judges its whole area and reads the context outside it that it needs, and it must not be told to investigate outside its scope further.
- Do not write the note from memory or from a scout summary that was not saved; every finding must carry `file:line` evidence and the cross-check's verdict.
- Do not invent a benchmark harness, dashboard, metric, stored hash or receipt; REPO-RULES §0b applies to the note as prose.
- Do not close or archive the plan, and do not clear `docs-pass.md`; the release does that after the user accepts.
- Do not stage, commit or move plan files with Git from the worktree; they live in the workspace root and the workflow plugin commits them.
- Do not add a test function; the test budget for this phase is 0 added, 0 changed, 0 deleted.

**Tests:**
- New, changed, deleted: none. Budget: 0 added, 0 changed, 0 deleted. The survey adds no test and the note is prose.
- Fast gate: this is a documentation-only change, so no cargo gate is rerun against unchanged code. Required: every created or edited plan file re-read for accuracy, the note's `file:line` references spot-checked against the tree, and `git diff --check`. The C3 code evidence at `9167690` remains valid because no product file changes.
- Conditional gates: rendered image, required - it produces the acceptance render and the requirement 13 evidence, using the exact command in build plan step 4. Agent generation: not affected.
- Slow gate (>2 minutes): none. The default 400 by 200 at 16 samples renders in well under a second in release mode, and the survey agents run no builds or tests.

**User test (acceptance):**
- **Executor:** user - acceptance of the survey findings and the rendered result is a user-owned judgment, and the plan's move-on gate is the user accepting it.
- 1. Read the dated survey note under `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/` (the note written in build plan step 5) and check that each finding carries `file:line` evidence and a cross-check verdict.
- 2. Open `/tmp/opencode/survey-final.png` and confirm it is the expected sphere over the sky gradient at 400 by 200.
- 3. Confirm that the note's summary matches what plan-c set out to do: PNG output, the five command-line options, and the standard-error progress line, with requirements 11 to 13 true.
- 4. State acceptance, or list the findings that need action before closure. Acceptance completes the phase; a concern leaves the plan open for a later remediation and, if it is a user decision, stays in the note's user-review list.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (minimal) are satisfied.
- [ ] The survey revision (`git rev-parse HEAD`) and the clean worktree are recorded in the note.
- [ ] Four area `ops-scout` sessions ran in parallel over the four survey areas, and their returns were saved.
- [ ] One independent cross-checking `ops-scout` judged every finding claim by claim, and the note shows each verdict.
- [ ] The note exists under `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/` with the run date in its name, every finding carries `file:line` evidence, and it covers complexity, duplication, dead code, redundant records, test bloat, stale docs, requirement drift and the user-review list.
- [ ] The note's `Release merge resolution` section is intact and the survey sections are written around it.
- [ ] The evidence render ran through the real command line: standard output empty, progress on standard error, PNG opens at 400 by 200, and the observation is in the note.
- [ ] No product, test or permanent-doc file changed; `git status --porcelain` in the plan-c worktree shows nothing, and `docs-pass.md` still holds its release item.
- [ ] Test budget respected: 0 test functions added, 0 changed, 0 deleted; no cargo gate rerun on unchanged code.
- [ ] The user accepted the survey findings and the rendered result.
- [ ] On acceptance: compress this file into `done/Z1-closing-survey-and-user-acceptance.md` and flip the `full-plan.md` Z1 row to `done`.
- [ ] The plan is not archived and `docs-pass.md` is not cleared; closure waits for the release.

**Exit:** the dated survey note exists with evidence, the user has accepted the survey findings and the rendered result, and the plan is ready for the release that closes it.
