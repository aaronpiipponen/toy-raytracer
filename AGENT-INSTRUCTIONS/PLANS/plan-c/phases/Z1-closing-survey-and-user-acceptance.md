## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** C1 (`done/C1-png-writer-and-command-line.md`) and C3 (`done/C3-progress-line.md`).
**Scope:** a read-only survey of everything this plan added or changed, one dated note in the plan's
`benchmarks/` directory, a final render through the real command line, and the user's acceptance of
the survey and the result. Findings are reported, never fixed here.
**Gate level:** minimal - the phase writes one plan-folder note and produces one render. It changes
no product code, test, configuration, schema or permanent documentation, so the documentation-only
gate applies, with the final render as acceptance evidence.
**Simplicity statement:** the survey reports findings and fixes nothing. It adds no test, no
remediation, no repair branch and no product or docs edit. There is no automated re-check beyond the
cross-check scout described below, no finding database and no scoring. Nothing is deleted.

**How this phase runs:** the plan assigns this survey and its note to the plan orchestrator, which
starts the read-only scout sessions in the background and writes the note from their returns. It is
not handed to `phase-implementer`, and the note is never written from memory. Where `ops-scout` is
not registered in the workspace, the registered read-only `seam-scout` is the equivalent area
reader.

**Current state (verified):**
- `src/png.rs:9` - `pub fn write_png(out: &mut impl Write, width: usize, height: usize,
  pixels: &[Colour]) -> io::Result<()>`, with `scanlines` at line 32, `zlib_stream` at line 47,
  `write_chunk` at line 64, `crc32` at line 77 and `adler32` at line 93.
- `src/main.rs:62` - `fn render(width: usize, height: usize, samples: usize, progress: &mut impl
  Write) -> io::Result<Vec<Colour>>`, the scene at line 53, the output writers `to_byte` at line 89
  and `write_ppm` at line 93.
- `src/main.rs:113` - `fn parse_args(args: &[String]) -> Result<Settings, String>`, with
  `option_value` at line 164, `parse_dimension` at line 170 and `resolve_format` at line 181.
- `src/main.rs:195` - `fn run(settings: &Settings) -> io::Result<()>`, and `fn main` at line 211,
  which reports a failed option parse with status 2 and a failed `run` with status 1.
- `tests/cli.rs:179` - `writes_a_png_whose_pixels_match_the_ppm_render`, `:217`
  `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit`, `:235`
  `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win`, `:288`
  `reports_progress_on_standard_error_and_keeps_standard_output_empty`, with the helpers `run` at
  line 34, `decode_png` at line 69, `inflate_stored` at line 138 and `read_ppm` at line 160.
- `src/main.rs:231` and `src/main.rs:238` - the two unit tests over `render`.
- `README.md:5-8` - the run example `cargo run --release -- --output image.png` and `cargo test`.
- `docs/requirements.md:34-41` - output and command-line requirements 11, 12 and 13.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md:39` - the rendered-image fallback sentence "Until the
  command-line phase lands, `cargo run --release > /tmp/opencode/render.ppm` instead."
- `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md:6-10` - the release entry for that fallback
  sentence.
- Code comments that name future plan work: `src/main.rs:7` (seeded randomness for "the plans
  add"), `src/hittable.rs:10` ("the materials plan adds") and `src/vec3.rs:21` ("the geometry plan
  adds"). All three predate C1.
- `git rev-parse HEAD` is `cb79276` at detailing time. The plan folder has no `benchmarks/`
  directory yet.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/plan-c/full-plan.md` - the binding design rules, the C1 and C3 scoped
  entries, and this phase's TODOs and Must not list.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C1-png-writer-and-command-line.md` - the frozen command-line
  and PNG contract the survey checks.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C3-progress-line.md` - the frozen progress contract.
- `docs/requirements.md` - items 11, 12 and 13 are the survey's acceptance criteria. Item 5's
  jittered sampling and gamma belong to the materials plan, so a difference there is an out-of-scope
  observation, not a finding against this plan.
- `README.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md`, `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md` -
  the product usage text and the deferred release item.
- `src/main.rs`, `src/png.rs`, `tests/cli.rs` - the changed code and tests.
- `AGENT-INSTRUCTIONS/BUILDING/REPO-RULES.md` - sections 0, 0a, 0b and 3a, and
  `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` for the comments and docs check.

**Build plan:**

1. Create `AGENT-INSTRUCTIONS/PLANS/plan-c/benchmarks/`. Record the surveyed revision with
   `git rev-parse HEAD`.
2. Start four read-only area scouts in parallel, one per area below. Each prompt names its area, the
   requirement or frozen contract it checks, and asks for every finding as a `path:line` with the
   evidence, the rule or requirement it breaks, and its severity. Each scout also reports
   observations outside its area separately. The areas are:
   - **PNG writer:** `src/png.rs` and the `to_byte`/`write_ppm` side of `src/main.rs`, against
     requirement 11: PNG signature, `IHDR` 8-bit truecolour RGB with no interlace, one `IDAT` of
     zlib-wrapped stored deflate blocks of at most 65535 bytes, filter byte 0 per scanline, CRC-32
     per chunk, Adler-32 trailer, dependency-free standard library only. Check for unnecessary
     complexity, duplication, dead code and redundant checks.
   - **Command line and settings:** `Settings`, `Format`, `DEFAULT_WIDTH`, `DEFAULT_HEIGHT`,
     `DEFAULT_SAMPLES`, `DEFAULT_OUTPUT`, `USAGE`, `parse_args`, `option_value`, `parse_dimension`,
     `resolve_format`, `run` and `main` in `src/main.rs`, against requirement 12 and the C1 frozen
     contract: the five options and their defaults, explicit `--format` winning over the extension,
     rejecting an unknown option, a missing value, an unparsable value, a dimension below 2, a
     sample count below 1, an unknown format and an unknown extension, no fallback path or format,
     and exit status 2 before rendering. Check for dead code, duplicated validation and drift from
     the C1 contract.
   - **Render loop and progress line:** `render` and its `run` wiring in `src/main.rs`, and
     `tests/cli.rs`, against requirement 13 and the C3 frozen contract: one carriage-return-updated
     integer percentage per completed row, one terminating newline, standard error only, no other
     output, no flush, no throttle, no terminal check, the same image bytes for the same options,
     and a failed progress write propagating as an error. Check test necessity and setup against
     REPO-RULES §3a and out-of-scope observations in the test helpers.
   - **Docs and records:** `README.md`, `docs/requirements.md` items 11 to 13,
     `AGENT-INSTRUCTIONS/LOCAL/gates.md:39`, `docs-pass.md`, and the three code comments listed in
     Current state that name future plan work, against the documentation style guide and
     REPO-RULES §0/§0b. Check that the docs are accurate, that the release deferral is correctly
     recorded, that no product doc refers to a plan, and that no product file carries a plan id,
     phase id or history.
3. After the four returns, start one independent read-only scout that re-checks every finding claim
   by claim against the code and marks it confirmed, rejected or uncertain with its own `path:line`
   evidence. It also reports any finding it judges invented.
4. Write the note at
   `AGENT-INSTRUCTIONS/PLANS/plan-c/benchmarks/closing-survey-2026-12-06.md`, using the date the
   survey actually runs in the filename. The note contains:
   - the surveyed revision, the date, and the area and cross-check scouts used;
   - every confirmed finding with its `path:line`, evidence and the rule or requirement it breaks;
   - the rejected and uncertain claims with the cross-check's reason;
   - the required categories: confirmed defects, out-of-scope observations, unnecessary complexity,
     duplication, dead code, redundant checks or records, test bloat, stale docs, and drift from the
     user's decisions;
   - the findings that need a user decision or a separate remediation round, as a user-review list;
   - the areas checked and found clean, with the evidence read for each.
5. Render the final scene through the real command line and record the command, exit status,
   standard output bytes, standard error shape and output file in the note.
6. Report the note and the rendered image to the user for acceptance. Record the user's answer.
   Fix nothing in this phase.

**Callers / wiring to update:**
- None. No product, test, configuration or permanent documentation file changes.

**Config / schema / migrations:**
- No configuration, schema or migration.
- Retained records and their named consumer/owner: the dated survey note under the plan folder. Its
  consumer is the user's acceptance of the plan result and the remediation or release decision that
  follows. It is a plan-folder survey record, not product data, and it stores no secrets.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-c/benchmarks/closing-survey-<YYYY-MM-DD>.md` - created: the dated read-only survey note.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Fix nothing. No product code, test, `Cargo.toml`, `Cargo.lock`, configuration, permanent doc or
  plan-row change beyond this phase's own completion bookkeeping.
- Do not narrow the survey to a diff-only review. Each area scout reads its whole area, and the
  cross-check re-reads every finding against the code.
- Every finding in the note carries its `path:line` evidence and the cross-check's confirmed,
  rejected or uncertain verdict. Do not write a finding from memory, from another document or from
  the plan text alone.
- Do not let a scout's guess become a finding: an uncertain claim is recorded as uncertain.
- Report findings, do not repair them. A confirmed defect or drift goes to the user-review list and
  then to a remediation round or the user's decision.
- Do not archive or close the plan. The plan is ready for the release after the user accepts.

**Tests:**
- New: none. Changed: none. Deleted: none. Budget: 0 added, 0 changed, 0 deleted. The survey adds
  no test function.
- Fast gate: no code change, so the documentation gate applies: reread the note after writing it,
  check every `path:line` target exists, and run `git diff --check`.
- Conditional gates: none changed. The final render is acceptance evidence, not a changed-seam gate.
  Agent generation is unaffected.
- Slow gate (>2 minutes): none. The default render at 400 by 200 with 16 samples is a short run.

**User test (acceptance):**
- **Executor:** user - the acceptance asks whether the rendered result and the survey findings are
  acceptable, which is a user judgment.
- The orchestrator first produces the evidence:
  1. Run `~/.cargo/bin/cargo run --release -- --output /tmp/opencode/plan-c-final.png`. Expect exit
     status 0, empty standard output, a standard error progress line whose last update is
     `rendering 100%` and whose last byte is one newline, and a PNG file at the named path.
  2. Check the PNG signature and dimensions, expecting 400 by 200, and record the command and
     result in the note.
- Then the user checks:
  1. Open `/tmp/opencode/plan-c-final.png` and confirm it shows the fixed scene: a sphere over a
     ground plane with the sky gradient, at 400 by 200, with no corruption or missing rows.
  2. Read
     `AGENT-INSTRUCTIONS/PLANS/plan-c/benchmarks/closing-survey-<date>.md` and confirm every
     finding is backed by the cited file and line.
  3. State acceptance of the result and the findings, or list the findings that must be fixed or
     decided. The answer is recorded, and it is the move-on evidence.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (minimal) are satisfied: the note
      is re-read, every cited path exists, and `git diff --check` passes.
- [ ] Four area scouts and one independent cross-check scout ran, and the note names the revision
      and the scouts used.
- [ ] Every finding in the note has `path:line` evidence and a confirmed, rejected or uncertain
      verdict from the cross-check.
- [ ] The note covers confirmed defects, out-of-scope observations, unnecessary complexity,
      duplication, dead code, redundant checks or records, test bloat, stale docs, drift from the
      user's decisions, and the user-review list.
- [ ] The final render ran through the real command line with the evidence recorded in the note.
- [ ] No product code, test, configuration, permanent documentation or other plan row changed.
- [ ] The user's acceptance, or the list of findings to fix or decide, is recorded.
- [ ] No fix was made in this phase.
- [ ] On acceptance: compress this file into
      `done/Z1-closing-survey-and-user-acceptance.md` (frozen contract only) and flip the
      `full-plan.md` status row to `done`. Do not archive the plan: the release closes it after the
      user authorizes closure.
- [ ] If the user lists findings, do not flip the row. Return them to the orchestrator as a
      remediation round or a user decision.

**Exit:** the dated survey note exists with every finding backed by `path:line` evidence and a
cross-check verdict, a final render through the real command line is recorded, and the user has
accepted the survey and the result or listed the findings that must be fixed or decided.
