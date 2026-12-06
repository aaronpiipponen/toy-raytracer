## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** C1 and C3 (both done): the PNG writer and command line, and the progress line.
**Scope:** a read-only closing survey of everything this plan added or changed, followed by the user's acceptance. One dated survey note is written into the plan's `findings/` from read-only scout returns; findings are reported to the user and are never fixed here. No product code, test, documentation, configuration or image changes. This is a survey and acceptance unit, not an implementation unit: the plan orchestrator runs it with read-only `ops-scout` children and writes the note itself; no `phase-implementer` is started for it, and the note is never written from memory.
**Gate level:** minimal - the unit changes no product code, tests or documentation; it writes one plan-folder note and runs the already-built binary. `minimal` is right because the only durable output is planning text, while the acceptance render is a read-only observation of existing behaviour.
**Simplicity statement:** no fixes, no refactor, no follow-up implementation, no new survey tooling, no test suite for the survey, and no stored copy of code. The survey records each finding once, with `file:line` evidence, and stops; anything needing product work goes to the user as a finding, not into this phase.

**Current state (verified):**
- `src/png.rs:1` - the module header describes the uncompressed-deflate PNG writer; `src/png.rs:11-16` - `pub fn write_png(out: &mut impl Write, width: usize, height: usize, pixels: &[Colour]) -> io::Result<()>`.
- `src/main.rs:23-42` - the default constants, `USAGE`, `Format` and `Settings`; `src/main.rs:60-89` - `render` with the progress writer; `src/main.rs:114-184` - `parse_args`, `parse_number`, `resolve_format`; `src/main.rs:186-201` - `run`; `src/main.rs:203-218` - `main` with its exit statuses.
- `tests/cli.rs:38-214` - the four integration tests: `writes_a_png_whose_pixels_match_the_ppm_render`, `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit`, `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win`, `reports_row_progress_on_standard_error_only`.
- `docs/requirements.md:34-41` - items 11 to 13: the dependency-free PNG with one IDAT of stored blocks and PPM kept, the five options with their defaults, the usage line and non-zero exit for bad input, and the progress line on standard error showing the share of rows done.
- `README.md:5-8` - the run example `cargo run --release -- --output image.png` and `cargo test`.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md:30-39` - the rendered-image conditional gate; line 39 still carries the fallback sentence deferred to the release.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md` - the release item for that fallback sentence.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/full-plan.md` status table and `Carry-overs` - the rows C1, C3 and Z1 and the deferred items the survey must report honestly.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/` does not exist yet; this unit creates it with the note.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C1-png-writer-and-command-line.md` - the C1 contract the PNG writer, options and exit statuses are surveyed against.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C3-progress-line.md` - the C3 contract the render loop and progress line are surveyed against.
- `docs/requirements.md` items 11 to 13 - the required behaviour the product is surveyed against.
- `README.md` - the usage text the survey checks for accuracy.
- `src/png.rs`, `src/main.rs`, `tests/cli.rs` - the files surveyed; read them in full only when a scout return is ambiguous.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the gate wording, read only; the deferred fallback sentence is not a defect for this phase.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md` and the plan's `Carry-overs` - the deferrals the survey must judge as deliberate rather than missing.

**Build plan:**

1. Start one read-only `ops-scout` (the canonical read-only scout named in `AGENT-INSTRUCTIONS/SUBAGENTS/README.md`) per survey area, in parallel, each with a fixed read list and the return shape `finding | file:line | evidence | requirement or contract it is judged against`. Do not merge areas, and do not start an implementer or any writing child. The areas:
   - **PNG writer** - `src/png.rs` against requirement 11 and the C1 contract: signature, IHDR fields, one IDAT of stored blocks with the 16-bit length and complement, filter byte `0` per scanline, CRC-32 per chunk, the `0x78 0x01` zlib header and the Adler-32 trailer; no crate, table, `unsafe` or compression.
   - **Command line and settings** - `src/main.rs:23-42` and `src/main.rs:114-184` against requirement 12 and the C1 contract: the five options, defaults 400 by 200, 16 samples, `render.png`, extension-resolved format with an explicit `--format` winning, the minimums, the repeated-option rule, and the usage-plus-exit-2 and `error:`-plus-exit-1 failure paths.
   - **Render loop, sampling and progress line** - `src/main.rs:44-112` and `src/main.rs:186-201` against requirement 13 and the C3 contract: one render loop, `samples` identical unjittered rays per pixel, the `\r{completed}/{height} rows` write with flush per row, the single terminating newline, propagation of a progress write error, nothing on standard output, and no second writer path.
   - **Docs and plan records** - `README.md`, `docs/requirements.md:34-41`, `AGENT-INSTRUCTIONS/PLANS/plan-c/scope.md`, `docs-pass.md`, and the `full-plan.md` status table and carry-overs, against the code: every usage statement accurate, the fallback sentence correctly deferred, no stale page, and no plan id or history in a permanent file.
2. Start one more independent read-only `ops-scout` as the cross-check. Give it the four area returns and the same files; it re-reads them and records, claim by claim, whether each finding and each "no finding" is supported by the named `file:line`. It must not merge or drop findings; it reports disagreements.
3. Write the dated note `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/Z1-closing-survey-<YYYY-MM-DD>.md` from those returns, using the date of the survey. The note states:
   - the revision surveyed (`git rev-parse HEAD` on branch `plan-c`) and the four areas with the files each covered;
   - every finding as `finding`, `file:line`, `evidence`, and the requirement or done contract it violates, or an explicit empty list per area;
   - the cross-check result per claim, including any disagreement and how it was resolved from the source file;
   - the items checked and found deliberate or deferred with their record (`docs-pass.md`, the plan's carry-overs), so they are not reported as defects;
   - what was not covered, stated plainly;
   - the acceptance-render result from step 4.
   Every finding in the note has concrete `file:line` evidence; a finding that cannot be traced to a line is not written. The note keeps the smallest fact per finding and copies no source block.
4. Produce the acceptance evidence through the real binary, and record the observed results in the note. Every command uses `--quiet` after `--release`, which suppresses cargo's own `Finished` and `Running` lines, so the program's own output is the only standard-error content judged here:
   - `~/.cargo/bin/cargo run --release --quiet -- --output /tmp/opencode/z1-accept.png` - expect exit status 0, empty standard output, one standard-error line updating as rows finish and ending with a newline, and a 400 by 200 `z1-accept.png` that opens showing the sphere and the blue-to-white sky;
   - `~/.cargo/bin/cargo run --release --quiet -- --format ppm --output /tmp/opencode/z1-accept.ppm` - expect exit status 0 and a file whose first line is `P3`;
   - `~/.cargo/bin/cargo run --release --quiet -- --width 1 --output /tmp/opencode/z1-bad.png` - expect exit status 2, the usage line on standard error, and no `/tmp/opencode/z1-bad.png`.
5. Present the note summary and the rendered image to the user and stop for acceptance. Do not fix anything a scout found; a real defect becomes a finding the user decides on, and if the user requires a fix, it is reported back to the orchestrator rather than done here.

**Callers / wiring to update:**
- None: no product symbol, caller or wiring changes in this unit.

**Config / schema / migrations:**
- None. No configuration key, schema or migration is added or changed.
- Retained records and their named consumer/owner: the single dated survey note in `findings/`, consumed by the user's acceptance decision and by the release that closes the plan. It lives only in the plan folder and is not product data; each finding is stored once with its evidence.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/Z1-closing-survey-<YYYY-MM-DD>.md` - created: the dated closing-survey note, one entry per finding with `file:line` evidence and the cross-check result.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/full-plan.md` - changed: the Z1 status row flips to `done` only after the user accepts.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/phases/Z1-closing-survey.md` - deleted: compressed into the done contract after acceptance.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/Z1-closing-survey.md` - created: the frozen contract after acceptance.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Change no product code, test, `docs/` page, `Cargo.toml`, `AGENT-INSTRUCTIONS/LOCAL/gates.md` or image file. The survey reports; it does not fix.
- Write the note only from the scout returns and source you re-read; never from memory, a summary or the phase document alone.
- Do not merge the four areas into one scout, and do not skip the independent cross-check.
- Every finding names a real `file:line` and the requirement, done contract or repository rule it violates. A finding without evidence is not written.
- Do not report the deferred `gates.md` fallback sentence or the plan's carry-overs as defects; judge them against their recorded deferral.
- Do not archive or close the plan: the release closes it after the user authorises closure. This unit only flips its own row once the user accepts.
- Do not claim a rendered image, page or service was observed without opening the produced file or running the command yourself.
- Do not start a `phase-implementer`, a writer or any other child that edits files; the only children are read-only `ops-scout` sessions.
- No plan id, phase id or history in a permanent file; the note is a plan record, not a docs page.

**Tests:**
- New/changed/deleted: none. This unit changes no code and adds no test; the C3 receipt on the unchanged revision `e000d66` remains the code evidence, and the acceptance commands above are runtime observations of existing behaviour.
- Fast gate: not rerun on the unchanged revision; reuse the C3 receipt. Reread the note for accuracy and confirm every path it names exists.
- Conditional gates: rendered image, exercised by the acceptance render in step 4, which is the survey's own evidence. Agent generation: not affected.
- Slow gate (>2 minutes): none. The acceptance renders use the defaults in release mode and finish well within a minute.

**User test (acceptance):**
- **Executor:** agent for steps 1 to 4; user for step 5, the plan-closure acceptance only the user owns.
- 1. Agent runs `~/.cargo/bin/cargo run --release --quiet -- --output /tmp/opencode/z1-accept.png`. The `--quiet` flag keeps cargo's own build lines off standard error. Expect exit status 0, empty standard output, one updating progress line on standard error ending with a newline, and a 400 by 200 PNG.
- 2. Agent opens `/tmp/opencode/z1-accept.png` with the `read` tool on that path and confirms it shows the sphere over the blue-to-white sky, with no blank, corrupt or differently sized image.
- 3. Agent runs `~/.cargo/bin/cargo run --release --quiet -- --format ppm --output /tmp/opencode/z1-accept.ppm` and confirms exit status 0 and a `P3` first line, then `~/.cargo/bin/cargo run --release --quiet -- --width 1 --output /tmp/opencode/z1-bad.png` and confirms exit status 2, the usage line and no output file.
- 4. Agent confirms the note exists, names the surveyed revision, and gives `file:line` evidence for every finding and for the cross-check result.
- 5. User reads `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/Z1-closing-survey-<YYYY-MM-DD>.md` and the rendered image, then states acceptance or names what must change. No acceptance is inferred from a passing run.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (minimal) are satisfied: the note was reread, every path it names exists, and no test or code gate was rerun on the unchanged revision.
- [ ] Four area scouts ran, each with its fixed read list, and one independent cross-check scout verified every claim by `file:line`; the note records both.
- [ ] The dated note exists in `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/`, names the surveyed revision, and backs every finding and every "no finding" with `file:line` evidence.
- [ ] Deferred and carried-over items are recorded as deliberate, with their record, not as defects.
- [ ] The acceptance render ran through the real command line at the defaults and was opened and observed; the PPM and rejected-input paths were observed too.
- [ ] No product code, test, documentation, configuration or image file changed.
- [ ] The user explicitly accepted the survey findings and the rendered result; acceptance is not inferred.
- [ ] On acceptance: compress this file into `done/Z1-closing-survey.md` (frozen contract only) and flip the `full-plan.md` Z1 row to `done`.
- [ ] The plan file is not archived here; the release closes the plan.

**Exit:** the dated survey note is written with every finding cross-checked and evidence-backed, the acceptance render has been observed, and the user has accepted the result and findings.
