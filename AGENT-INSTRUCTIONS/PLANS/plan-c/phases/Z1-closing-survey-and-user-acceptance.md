## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** C1 (`phases/done/C1-png-writer-and-command-line.md`) and C3r
(`phases/done/C3r-progress-line.md`), verified at head `8b6c026`.
**Scope:** the plan's one closing survey: a full read-only survey of every area C1 and C3r added or
changed, a dated note in `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/`, the fixed scene rendered and
compared with requirements 11 to 13, and the user's acceptance of the result. Findings go to the user
and are not fixed here. No source, test, `docs/`, `README.md` or `Cargo.toml` change; no new test, no
refactor, no remediation.
**Gate level:** minimal - the phase writes only one plan-folder note and changes no product behavior,
config, schema or test, so the minimal gate (changed-file reread, accurate paths) is the honest bar;
the rendered image is survey evidence, not a new code gate.
**Simplicity statement:** this phase never fixes what it finds. Every finding, including a clear
one-line defect, goes into the note and to the user. The survey adds no test, no checker script, no
second note and no survey machinery.

**Current state (verified):**
- Branch range for the survey: `e1293ef..8b6c026`, the whole branch from its start. It touches
  `README.md`, `src/main.rs`, the new `src/png.rs` and the new `tests/cli.rs`.
- `src/png.rs:1-101` - the PNG writer: `SIGNATURE` (`:8`), `MAX_STORED_BLOCK` (`:11`),
  `write_png` (`:14-37`), `scanline_data` (`:39-52`), `zlib_stream` (`:54-68`), `write_chunk`
  (`:70-77`), `crc32` (`:79-90`), `adler32` (`:92-101`).
- `src/main.rs:23-28` - `DEFAULT_WIDTH` 400, `DEFAULT_HEIGHT` 200, `DEFAULT_SAMPLES` 16,
  `DEFAULT_OUTPUT` `render.png`, `USAGE`; `:30-42` - `Format` and `Settings`; `:44-58` -
  `ray_colour` and `scene`; `:60-83` - `render` with the progress update and the closing newline;
  `:85-168` - `parse_args`, `value_of`, `parse_usize`, `resolve_format`; `:170-173` - `to_byte`;
  `:175-193` - `write_ppm`; `:195-221` - `run` and `main`; `:223-239` - two unit tests.
- `src/main.rs:3-11` - the module list. `mod rng;` carries `#[allow(dead_code)]` and a comment at
  `:7-8` because no code on this branch reads the generator.
- `tests/cli.rs:1-303` - one test file with three tests: `writes_a_png_whose_pixels_match_the_ppm_render`
  (`:22-90`), `rejects_an_unknown_option_and_an_unparsable_value_with_a_non_zero_exit` (`:92-114`),
  `selects_the_format_from_the_output_extension_and_lets_an_explicit_format_win` (`:116-173`), plus
  the helpers `run` (`:8`), `scratch_dir` (`:15`), `decode_png` (`:175`), `read_ppm` (`:258`),
  `crc32` (`:281`) and `adler32` (`:294`).
- Test functions in the tree total 8: `src/main.rs` 2, `src/sphere.rs` 2, `src/rng.rs` 1,
  `tests/cli.rs` 3. That is 5 unit tests and 3 binary tests.
- `docs/requirements.md:32-41` - items 11 to 13, the output, command-line and progress contract;
  `:43-45` - item 14, the quality bar. `README.md:1-10` - the product sentence and the run example
  `cargo run --release -- --output image.png`.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map. It names `src/main.rs`, `src/vec3.rs`,
  `src/ray.rs`, `src/camera.rs`, `src/aabb.rs`, `src/hittable.rs`, `src/sphere.rs`, `src/plane.rs`,
  `src/triangle.rs`, `src/material.rs` and `src/rng.rs`, and it does not name `src/png.rs`. Some
  named modules exist only on other plan branches; the survey reports this, it does not fix it.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md:33-39` - the rendered-image gate command and the fallback
  sentence "Until the command-line phase lands, `cargo run --release > /tmp/opencode/render.ppm`
  instead." `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md:6-10` records deleting that sentence as a
  release item, because the file is shared by every worktree.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-c-C3.md` - the settled merged render seam, including
  the release resolution of `to_byte`'s gamma-2 wording and the `#[allow(dead_code)]` removal.
- No earlier survey note exists in this plan folder, so the finding classes are the binding ones in
  `AGENT-INSTRUCTIONS/PLANNING/PLAN-AUTHORING-SCOPING.md` §3b, and the survey has one round: the
  whole branch.
- Image evidence at head `8b6c026`: `target/release/toy-raytracer --width 16 --height 8 --samples 2
  --output <ppm>` writes an image with SHA-256
  `a71cecd23226f045a2de92238d4c1d872dc34a8316103526655eafca5d4b56c5`; standard output is empty;
  standard error is one line with eight carriage returns and ends `100%\n`.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANNING/PLAN-AUTHORING-SCOPING.md` §3b - the binding "Closing survey phase"
  and "Survey method" rules this phase follows exactly.
- `docs/requirements.md` - whole file; the plan delivers items 11 to 13 and item 14 is the quality
  bar.
- `README.md` - whole file; its description and run commands must stay true.
- `src/png.rs`, `src/main.rs` - whole files; every product area of this plan lives here.
- `src/vec3.rs`, `src/ray.rs`, `src/camera.rs`, `src/hittable.rs`, `src/sphere.rs`, `src/rng.rs` - read
  as context for survey judgments; the plan must not have changed them.
- `tests/cli.rs` - whole file; the only binary-level tests, with their PNG and PPM decoding helpers.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/phases/done/C1-png-writer-and-command-line.md` and
  `phases/done/C3r-progress-line.md` - the frozen contracts the survey checks the code against.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-c-C3.md` - the settled render seam and the release
  resolution.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md`, `AGENT-INSTRUCTIONS/LOCAL/project.md`,
  `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the deferred doc item, the repository map and the gate
  commands.

**Build plan:**
1. No code is written and no phase-implementer runs this phase. The plan's orchestrator executes it,
   because the binding survey method assigns the dispatch and the note to the orchestrator and no
   implementer or other child writes the note. Child scouts stay read-only.
2. The orchestrator dispatches one independent read-only `ops-scout` per area, the four areas below
   running in parallel. Each dispatch names the area and its files, says the scout reads whatever
   context outside that area it needs to judge it, and says to report an out-of-scope problem it
   notices with the evidence already in hand instead of investigating it. No dispatch tells a scout
   to report only on a diff; this is a whole-branch survey of `e1293ef..8b6c026`. Scouts report
   `file:line` evidence for each finding and run no tests or builds.
   - Area 1 - PNG writer (C1): `src/png.rs`; requirement 11; the signature, the `IHDR` fields
     (8-bit truecolour RGB, filter 0, no interlace), one `IDAT` of stored deflate blocks of at most
     `MAX_STORED_BLOCK`, the `0x78 0x01` zlib header, the block length complement, the Adler-32
     trailer, one CRC-32 per chunk, one filter byte of 0 per scanline, and whether the writer can
     panic or truncate for the sizes the command line accepts. Check that no crate, build script or
     real compressor exists and that nothing in the file is unused.
   - Area 2 - command line and settings (C1): the option parsing and the files behind it, that is
     `src/main.rs:23-42` (`DEFAULT_*`, `USAGE`, `Format`, `Settings`), `:85-168`
     (`parse_args`, `value_of`, `parse_usize`, `resolve_format`), `:195-221` (`run`, `main`) and
     `tests/cli.rs`; requirement 12; the five options and their defaults 400, 200, 16, `render.png`
     and the extension-derived format, an explicit `--format` winning over the extension, an unknown
     option, an unparsable value, a `--samples` of 0, a size below 2 and an unknown extension each
     printing the usage line and exiting non-zero (2 for rejected input, 1 for a write failure), no
     silent fallback path, and one resolved `Settings` per render.
   - Area 3 - render loop, output and progress line (C1 + C3r): `src/main.rs:44-83` (`ray_colour`,
     `scene`, `render`), `:170-193` (`to_byte`, `write_ppm`) and `:195-204` (`run`); requirements 5,
     6 and 13; the progress line on standard error with one `\r` update per finished row, ending at
     `100%` with one newline, standard output empty, the image file the only image destination, and
     the same options producing the same bytes. Check that `samples` really averages that many
     identical rays with no jitter, that `to_byte` clamps and scales with no gamma, that no timer,
     throttle, verbosity option or configuration key exists, and that the progress percentage cannot
     decrease or leave stale characters. Requirement 13 is the one statement of the progress
     behavior.
   - Area 4 - tests, docs and drift: every `#[cfg(test)]` module in `src/` and `tests/cli.rs`;
     `docs/requirements.md`, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/project.md`,
     `AGENT-INSTRUCTIONS/LOCAL/gates.md` and `docs-pass.md`; test count against REPO-RULES §3a (8
     functions: is any test bloat, is required behavior unproven, do the CLI tests assert public
     behavior only), stale or wrong prose, plan or phase references in code and comments, and drift
     from the done C1 and C3r contracts, from the shared design and from the user's decisions. Check
     specifically that the repository map names every module present in `src/`, including
     `src/png.rs`, and that the `gates.md` fallback sentence is the release item `docs-pass.md`
     records, not a plan finding.
3. Then the orchestrator dispatches exactly ONE independent read-only `ops-scout` that cross-checks
   all findings together, claim by claim with evidence. There is no per-area checker.
4. The orchestrator itself writes the dated note
   `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-2026-12-08.md` from the saved returns.
   The note states the date, the survey round (the whole branch `e1293ef..8b6c026`), the four areas
   and their files, the one cross-check pass, and each finding under its class with `file:line`
   evidence: unnecessary complexity, duplication, dead code, redundant checks or records, test bloat,
   stale docs, and drift from the user's decisions or the done contracts. It lists out-of-scope
   observations separately, names a user-review list for any big change or user-owned decision, and
   states plainly that nothing was fixed here.
5. The orchestrator renders the fixed scene and compares it with requirements 11 to 13, once, through
   the real command line. Build with `~/.cargo/bin/cargo build --release`, then run
   `target/release/toy-raytracer --width 80 --height 40 --samples 4 --output /tmp/opencode/render-z1.png`
   with `2>/tmp/opencode/render-z1.err >/tmp/opencode/render-z1.out`; expect exit status 0, an empty
   `/tmp/opencode/render-z1.out`, and a standard-error file of one line ending `100%` and a newline.
   Open the PNG with the `read` tool and confirm the sphere over the blue-to-white sky gradient at 80
   by 40. Then run
   `target/release/toy-raytracer --width 16 --height 8 --samples 2 --format ppm --output /tmp/opencode/render-z1.ppm`
   and confirm `sha256sum` prints
   `a71cecd23226f045a2de92238d4c1d872dc34a8316103526655eafca5d4b56c5`; if it differs, read file line
   4 (row 0, column 0) for `165 201 255`, line 76 (row 4, column 8) for `145 109 253` and line 131
   (row 7, column 15) for `129 255 128` as the finer evidence. A render failure or a different image
   is a finding in the note, not something fixed in this phase. Delete the temporary output files
   afterwards.
6. The orchestrator presents the note path, a short summary of the findings and out-of-scope
   observations, the image result and the user-review list to the user, and asks the user to accept
   or name what should change. This is the phase's acceptance; nothing is fixed inside it.

**Callers / wiring to update:**
- None: the phase changes no signature, caller, route, config key or import.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: one plan-folder note, read by the user and the
  plan orchestrator when it decides whether the plan may close. It is plan state, not product data.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-2026-12-08.md` - created: the dated survey note, findings, out-of-scope observations and user-review list.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not edit any file under `src/`, `Cargo.toml`, `docs/`, `README.md` or `AGENT-INSTRUCTIONS/LOCAL/`;
  the survey reports findings and fixes none of them.
- Do not fix a defect found here, however small or clear; every finding goes into the note and to
  the user. Do not open remediation work in this phase.
- Do not add a test, a checker script, a second note or any survey machinery; the note is the only
  artifact.
- Do not run the survey with per-area checkers or more than one cross-check pass; the method is one
  scout per area in parallel, then exactly one cross-checking scout, then the orchestrator's note.
- Do not tell a scout to report only on a diff, and keep `ops-scout` read-only: no edits, no test or
  build commands, no writes.
- Do not decide a user-owned question or approve a big change for the user; those go to the
  user-review list.
- Do not mark the plan closed or archived and do not touch the release; closure needs explicit user
  authorization after this phase and the later user test.
- Do not edit the `UT` row; it stays `ready`.
- Do not add plan or phase references in code comments; no code changes are made anyway.

**Tests:**
- New/changed/deleted: none. No behavior changes, and the phase budget is unused.
- Fast gate: no build or test gate, because no code changes. Re-read the note after writing and check
  that every path, requirement item and `file:line` it cites exists and says what the note claims.
  The note lives under the shared `AGENT-INSTRUCTIONS/` link, so `git diff --check` in the worktree
  does not cover it.
- Conditional gates: the rendered-image gate runs once by the orchestrator as the survey's image
  evidence (step 5), not as a code gate. Agent generation: none, no subagent or model file changes.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** user - acceptance of the survey results and the rendered image is the user's
  decision.
- 1. The orchestrator renders through the real command line as step 5 states, confirms exit 0, empty
  standard output, one standard-error line ending `100%\n`, the 80 by 40 PNG opened and looked at,
  and the 16 by 8 PPM checksum `a71cecd23226f045a2de92238d4c1d872dc34a8316103526655eafca5d4b56c5`
  with the three named pixel lines, and deletes the temporary files.
- 2. The orchestrator presents the note path
  `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-2026-12-08.md`, its findings grouped by
  class with `file:line` evidence, its out-of-scope observations, its user-review list, and the image
  result. Nothing is fixed.
- 3. The user accepts the survey results and the rendered image, or names what should be changed. On
  acceptance the phase is done; on a requested change, the orchestrator records it and routes it as
  remediation outside this phase.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] The binding survey method was followed exactly: four area scouts in parallel, one
  cross-checking scout over all findings, and the orchestrator wrote the note.
- [ ] The dated note exists in `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/` and lists every finding by
  class with `file:line` evidence, its out-of-scope observations, its user-review list, the survey
  round `e1293ef..8b6c026`, and the statement that nothing was fixed.
- [ ] No file under `src/`, `Cargo.toml`, `docs/`, `README.md` or `AGENT-INSTRUCTIONS/LOCAL/`
  changed in this phase, and no finding was fixed.
- [ ] The fixed scene was rendered once through the real command line and compared with requirements
  11 to 13: PNG written to the named path, options and defaults honoured, progress line on standard
  error, standard output empty, and the same image bytes as the named reference. The result is
  recorded in the note.
- [ ] The user accepted the survey results and the rendered image.
- [ ] No test was added, changed or deleted; the verification evidence reports 0 added, 0 changed, 0
  deleted.
- [ ] On acceptance: compress this file into
  `phases/done/Z1-closing-survey-and-user-acceptance.md` (frozen contract only: the note path, the
  accepted result and the user-test handoff), flip the `full-plan.md` Z1 row to `done` and repoint
  its Phase file to the done path; leave the `UT` row `ready` and report it, because the user-test
  phase has no phase document, advancer or implementer. Do not close or archive the plan.
- [ ] Revision-bound evidence exists for the note and the image check; separate acceptance is the
  user's decision above.

**Exit:** the dated survey note exists with its findings and user-review list, the rendered image is
compared with requirements 11 to 13, and the user has accepted the result; the `UT` row is `ready` and
reported for the later user test.
