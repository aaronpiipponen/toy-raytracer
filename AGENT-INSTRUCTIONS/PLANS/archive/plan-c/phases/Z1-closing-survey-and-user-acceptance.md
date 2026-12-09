## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** C1 and C3 (frozen contracts in `phases/done/C1-png-writer-and-command-line.md` and
`phases/done/C3-progress-line.md`).
**Scope:** a read-only closing survey of everything this plan added or changed, recorded in one
dated note under the plan's `findings/` directory, then the user's acceptance of the note and of a
rendered image produced through the real command line. The phase changes no product code, test,
configuration or documentation, and fixes no finding.
**Gate level:** minimal. The phase writes one plan-folder note and runs the acceptance render, so
the minimal gate applies: the note is reread, every path and `file:line` claim in it is checked, and
the render is opened and inspected. No code, config, schema, permission or test surface changes.
**Simplicity statement:** one dated note, four area surveys and one cross-check. Findings are
reported, never fixed here. The survey covers only the files this plan changed, not the materials
plan's scattering, jitter or gamma work and not the geometry plan's shapes. No test, configuration
key, documentation page, tool or recovery path belongs to this phase.

**Current state (verified):**
- `src/png.rs:17-36` - `pub fn write_png(out: &mut impl Write, width: usize, height: usize,
  pixels: &[Colour]) -> io::Result<()>` writes the signature, `IHDR`, one `IDAT` of stored deflate
  blocks and `IEND`. `src/png.rs:39-51` `scanlines` writes a zero filter byte per row, `:54-78`
  `zlib_stream` wraps the raw scanlines, `:81-87` `write_chunk` writes each CRC, and `:90-114` hold
  `crc32` and `adler32`. Requirement 11 owns this behavior.
- `src/main.rs:23-28` - the default width, height, sample count and output path, and the usage line.
- `src/main.rs:30-42` - `Format` and `Settings`, the one resolved settings value.
- `src/main.rs:127-184` - `parse_args(&[String]) -> Result<Settings, String>` parses the five
  options, rejects an unknown option and an unparsable value, and requires a width and height of at
  least 2 and at least 1 sample. `src/main.rs:187-196` `resolve_format` lets an explicit format win
  over the output extension and rejects an unknown extension without an explicit format.
- `src/main.rs:200-217` - `run(&Settings) -> io::Result<()>` renders once, writes the row-percentage
  line to standard error through the `render` callback, terminates it with a newline, then writes the
  chosen format to the output path.
- `src/main.rs:219-234` - `main` prints usage on standard error and exits with status 2 for a bad
  argument, and prints the render or write error and exits with status 1. Standard output carries
  nothing.
- `src/main.rs:63-86` - `render(width, height, samples, progress: &mut dyn FnMut(usize))` loops rows
  top to bottom and calls `progress(height - row)` after each finished row. This plan does not touch
  the ray, sampling, scene or camera work. `src/main.rs:93-110` `write_ppm` is the single PPM path,
  reachable through `--format ppm` or a `.ppm` output path.
- `tests/cli.rs` - `writes_a_png_whose_pixels_match_the_ppm_render` (`:9-50`),
  `reports_row_progress_on_standard_error_and_keeps_standard_output_clean` (`:52-89`),
  `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit` (`:91-114`) and
  `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win` (`:116-149`), with
  `ScratchDir` (`:151-171`), `run` (`:173-179`) and the PNG and PPM readers (`:181-312`).
- `README.md:5-8` - the run example `cargo run --release -- --output image.png` and `cargo test`.
- `docs/requirements.md:32-41` - output and command-line requirements 11, 12 and 13.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md:39` - the rendered-image fallback sentence that is deferred to
  the release, recorded in `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md`.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/` does not exist. The phase creates it and writes one
  note there.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/plan-c/full-plan.md` - the binding design rules, the carry-overs and the
  Z1 scope. This phase surveys the plan's own work.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/phases/done/C1-png-writer-and-command-line.md` and
  `AGENT-INSTRUCTIONS/PLANS/plan-c/phases/done/C3-progress-line.md` - the frozen contracts the survey
  checks the code against.
- `src/png.rs`, `src/main.rs`, `tests/cli.rs` - the files the survey reads.
- `README.md`, `docs/requirements.md`, `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md`,
  `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the documentation the survey reads.
- `AGENT-INSTRUCTIONS/SUBAGENTS/README.md` - `ops-scout` is the read-only survey agent the
  orchestrator starts. It never edits and never runs tests or builds.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the style for the note.

**Build plan:**

The plan orchestrator executes this phase. It starts each `ops-scout` as a background read-only
child, consumes every report, and writes the note itself. No product phase implementer is involved.

1. Create `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/` and write the note at
   `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-<YYYY-MM-DD>.md`, with `<YYYY-MM-DD>` the
   date the note is written. The note records the surveyed commit from `git rev-parse HEAD` in the
   `plan-c` worktree, then one section per area below, then a cross-check section, then the
   acceptance-render record. Each finding is one short statement of the behavior, one severity
   (`blocker`, `major`, `minor`), and `file:line` evidence. An area with nothing to report says
   `No finding.` and names what it checked.
2. Area A, PNG writer. Start one `ops-scout` with this brief: read `src/png.rs`, the PNG reader in
   `tests/cli.rs` (`decode_png` and its checksums), and requirement 11 in `docs/requirements.md`.
   Check the signature, `IHDR` fields, one `IDAT` of stored deflate blocks, the filter byte, the
   CRC-32 per chunk, the Adler-32 trailer and the absence of a dependency. Report every discrepancy
   from requirement 11 or from the C1 frozen contract with `file:line` evidence.
3. Area B, command line and settings. Start one `ops-scout` with this brief: read `src/main.rs`
   (`parse_args`, `resolve_format`, `Settings`, `Format`, `main`), the three CLI tests in
   `tests/cli.rs`, requirement 12 in `docs/requirements.md`, and the README run example. Check the
   five options, the defaults 400 by 200, 16 samples and `render.png`, explicit-format precedence,
   the rejection of an unknown option, an unparsable value, an unknown format and an unknown
   extension, the non-zero exits, the absence of an output file on a bad argument, and clean standard
   output on success. Report every discrepancy with `file:line` evidence.
4. Area C, render loop and progress. Start one `ops-scout` with this brief: read `render` and `run` in
   `src/main.rs`, the progress test in `tests/cli.rs`, requirement 13 in `docs/requirements.md` and
   the domain invariants in `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md`. Check that progress goes
   only to standard error and only through the `run` callback, that the line is rewritten in place
   and terminated, that both output formats report progress, that standard output carries nothing, and
   that the same options produce byte-identical images, single-threaded, free of `unsafe` and
   dependency-free. Report
   every discrepancy with `file:line` evidence.
5. Area D, documentation this plan touches. Start one `ops-scout` with this brief: read `README.md`,
   the output and command-line items in `docs/requirements.md`, `docs-pass.md` and the rendered-image
   gate in `AGENT-INSTRUCTIONS/LOCAL/gates.md`. Check that every statement matches the code and the C1
   and C3 contracts, that the README command is the real command line, and that the only deferred
   `gates.md` item is the fallback sentence recorded in `docs-pass.md`. Report every stale or wrong
   statement with `file:line` evidence.
6. Cross-check. After the four area returns, start one independent `ops-scout` with the draft note and
   the files it names. Ask it to check every finding claim by claim against the code and docs, mark
   each claim supported or unsupported with `file:line` evidence, and report any claim the note makes
   that the code contradicts. It does not survey a fifth area and adds no finding of its own. The
   orchestrator removes or rewrites every unsupported claim before the note is final, and records the
   cross-check result in the note.
7. Run the acceptance render at the surveyed commit, from the `plan-c` worktree:
   `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/acceptance.png`
   and
   `~/.cargo/bin/cargo run --release -- --output /tmp/opencode/acceptance-full.png`.
   Confirm exit status 0, empty standard output, one terminated progress line on standard error, and
   that both PNG files open and show the fixed scene. Record the two commands and their observed
   results in the note.
8. Present the note, the two images and a one-paragraph summary to the user. The user accepts or
   rejects the survey and the rendered result. A finding the user wants fixed leaves this phase as a
   user decision or a remediation unit, never as an edit inside this phase.

**Callers / wiring to update:**
- None. The phase changes no source, test, configuration or documentation file. The only written
  file is the dated note in the plan folder.

**Config / schema / migrations:**
- None. No configuration key, schema or migration.
- Retained records and their named consumer/owner: the dated closing-survey note. Its consumer is the
  user's acceptance decision and the release that archives the plan. The plan folder owns it.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-<YYYY-MM-DD>.md` - created: the dated
  closing survey with per-area findings, the cross-check result and the acceptance-render record.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not edit product code, tests, `Cargo.toml`, `Cargo.lock`, `README.md`, `docs/requirements.md`,
  `AGENT-INSTRUCTIONS/LOCAL/gates.md` or `docs-pass.md`. The survey is read-only.
- Do not fix a finding inside this phase. Every finding goes to the user, and the phase's own row is
  the only plan state it changes.
- Do not merge the four area surveys into one child, and do not skip the cross-check.
- Do not write the note from memory. Every finding carries `file:line` evidence, and the note records
  the surveyed commit.
- Do not survey the materials plan's scattering, jitter or gamma work, the geometry plan's shapes, or
  any file this plan did not change. Do not report them as defects.
- Do not touch the `UT` row. Its status is `ready`, and the user test runs after this phase.
- Do not archive the plan, mark it complete or write `findings/` anywhere but the plan folder.
- No dependency, no test function, no configuration key and no `docs/` page belongs to this phase.

**Tests:**
- New/changed/deleted: none. This phase changes no behavior, so it adds no test function. Budget: 0
  added, 0 changed, 0 deleted.
- Fast gate: not required for a plan-folder note outside the project tree. Reread the note, check
  every path and `file:line` claim, and confirm with `git status --short` in the `plan-c` worktree that
  the phase changed no project file.
- Conditional gates: the rendered-image gate is the acceptance render in `Build plan` step 7. It is
  required because the acceptance step is a real render through the command line. No other
  conditional gate is affected.
- Slow gate (>2 minutes): none. The default 400 by 200 at 16 samples renders in well under a minute in
  release mode.

**Acceptance test:**
- **Executor:** user.
- This phase ends in the user's acceptance of the plan's result, so the judgment needs the user's own
  reading of the survey and the rendered image. The agent prepares all evidence and runs every
  command.
1. The agent writes the note and runs the two acceptance renders from `Build plan` step 7. Expected:
   status 0, empty standard output, a terminated progress line on standard error, and two PNG files
   that open and show the fixed scene.
2. The agent presents `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-<YYYY-MM-DD>.md`, the
   two images, and a one-paragraph summary of findings.
3. The user reads the note and inspects the images. Acceptance means the user states that the note
   records the plan's result with evidence and that the rendered image matches requirements 11 to 13.
   A rejection states which findings or image aspects block acceptance.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (minimal) are satisfied.
- [ ] The dated note exists at the named path and records the surveyed commit.
- [ ] The note has one section for each of the four areas and a cross-check section, and every
      finding carries a severity and `file:line` evidence. Unsupported claims were removed.
- [ ] The four area `ops-scout` reports and the cross-check `ops-scout` report each ran and their
      results are reflected in the note.
- [ ] No product code, test, configuration or documentation file changed. `git status --short` in
      the `plan-c` worktree shows no project change from this phase.
- [ ] The two acceptance renders ran through the real command line, both PNG files open and show the
      fixed scene, standard output stayed empty and progress appeared on standard error.
- [ ] Test budget respected: 0 test functions added, changed or deleted.
- [ ] The user accepted the note and the rendered result.
- [ ] On user acceptance: compress this file into
      `phases/done/Z1-closing-survey-and-user-acceptance.md` (frozen contract only), flip this row in
      `full-plan.md` to `done`, and report the plan ready for the release. Do not archive it. The
      release archives it only after explicit user authorization.
- [ ] The `UT` row has status `ready` and is reported.

**Exit:** the dated closing-survey note records the plan's result with evidence, and the user has
accepted the survey and the rendered image.
