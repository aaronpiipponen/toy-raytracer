## Phase C3 - Progress line

**Status:** active.
**Depends on:** C1 (`phases/done/C1-png-writer-and-command-line.md`): the resolved settings, the
single render path and the stderr-only rule it froze.
**Scope:** report the share of rows finished on standard error while `render` runs, overwriting one
line per update and terminating that line when the last row is done. No option, no timing, no change
to pixels.
**Gate level:** minimal - one small change in one file to ephemeral standard-error output, with no
data, contract, schema, state or trust boundary at risk. The plan sets this level, and the phase
still runs the fast phase gate and the rendered-image conditional gate because the render loop and
its runtime output change. Those checks are the phase's floor, not the weaker minimal default.
**Simplicity statement:** no percentage formatting, no timing, no throttling, no TTY detection, no
`--quiet`/`--verbose` flag, no buffering and no thread. The progress writer is passed in from `run`,
so `render` has no hidden I/O and a failed progress write propagates instead of being swallowed.
Nothing is deleted; no legacy path exists.

**Current state (verified):**
- `src/main.rs:14` - `use std::io::{self, Write};`, so `io::stderr()` and `Write` are already in
  scope in `main.rs`.
- `src/main.rs:60-78` - `/// Render every pixel's colour, row by row from the top, averaged over
  `samples` rays.` followed by
  `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`. The outer loop is
  `for row in (0..height).rev()`; it fills `pixels` and returns it at line 77, with no I/O.
- `src/main.rs:178-187` - `fn run(settings: &Settings) -> io::Result<()>` calls
  `render(settings.width, settings.height, settings.samples)` at line 180 and then writes one file.
- `src/main.rs:206-222` - `mod tests` holds `the_center_pixel_shows_the_sphere_facing_the_camera`
  (line 210) and `the_top_row_is_sky` (line 217); both call `render(200, 100, 16)`.
- `src/main.rs:189-204` - `main` resolves the options once, exits 2 on a parse error (after
  printing `USAGE`) and 1 on a run error, printing to standard error.
- `docs/requirements.md:41` - item 13: "While rendering, a progress line on standard error shows
  the share of rows done."
- `src/png.rs`, `tests/cli.rs`, `README.md` - unchanged by this phase. `tests/cli.rs` never asserts
  that standard error is empty on success, so the new progress output does not break it.
- There is no progress output, no callback and no writer parameter in `render` today.

**Read first (do not invent):**
- `src/main.rs` - the whole file. The `render` loop, `run` and the two unit tests are the only
  sites this phase edits.
- `docs/requirements.md:41` - item 13, the behaviour being added.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/phases/done/C1-png-writer-and-command-line.md` - the frozen
  "progress only on standard error, stdout clean" contract and the render seam.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image command this phase
  runs. Read only, never edited.

**Build plan:**

1. `src/main.rs`, `render` - add a progress writer and per-row reporting:
   - Before:
     `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`
   - After:
     `fn render(width: usize, height: usize, samples: usize, progress: &mut impl Write) -> io::Result<Vec<Colour>>`
   - Update the doc comment to say the function renders row by row, averaged over `samples` rays,
     and reports each finished row to `progress`.
   - Declare `let mut rows_done = 0usize;` before the outer loop. Leave the two loops and the pixel
     arithmetic exactly as they are.
   - After the inner `for column in 0..width` loop ends (so the whole row is complete), do:
     `rows_done += 1;` then `write!(progress, "\r{rows_done}/{height}")?;`. The `\r` overwrites the
     previous update; `height` is the row total. `usize` division and percentages are not used.
   - After the outer loop ends, `writeln!(progress)?;` so the finished line is terminated and the
     shell prompt or later output is not glued onto it.
   - Replace the final `pixels` expression with `Ok(pixels)`.
   - Stderr is unbuffered in Rust, so no `flush` call is needed and none is added.

2. `src/main.rs`, `run` - pass standard error in:
   - Before: `let pixels = render(settings.width, settings.height, settings.samples);`
   - After: `let mut progress = io::stderr();` then
     `let pixels = render(settings.width, settings.height, settings.samples, &mut progress)?;`
   - Nothing else in `run` changes; the image is still built in memory and written once with
     `fs::write`.
   - Do not use `let _ =` for the progress call: the `?` keeps a failed write loud.

3. `src/main.rs`, tests - adapt both existing tests to the new signature:
   `render(200, 100, 16, &mut io::sink()).expect("render succeeds")`. `io` is imported at the top
   of the file and `use super::*` brings it into the test module. Keep both assertions and both
   sample sizes exactly as they are. Do not add a test for the progress text, its cadence or the
   writer output; the acceptance step observes the line.

4. No documentation change. `docs/requirements.md` item 13 already states this behaviour, the
   command line and the README usage are untouched, and `AGENT-INSTRUCTIONS/LOCAL/gates.md` stays
   read only. Its stale rendered-image fallback sentence remains a release item in `docs-pass.md`.

**Callers / wiring to update:**
- `src/main.rs:180` - `run` is the only production caller of `render`; it supplies `&mut io::stderr()`.
- `src/main.rs:212` and `src/main.rs:219` - the two unit tests supply `&mut io::sink()` and unwrap
  the `io::Result`.
- No other module or test calls `render`; `write_ppm`, `png::write_png`, `main` and the settings
  code are unchanged.

**Config / schema / migrations:**
- No configuration file, no schema and no migration. The progress line has no option and no stored
  setting.
- Retained records and their named consumer/owner: none. The progress updates are ephemeral standard
  error output, not a log or receipt.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: `render` gains the progress writer and per-row reporting; `run` passes
  standard error; the two unit tests pass `io::sink()` and unwrap the result.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Progress goes only to the writer `run` passes, which is standard error. No progress on standard
  output, in the image file, in the settings and no image bytes on standard output.
- No timing, throttling, percentage formatting, TTY detection, `--quiet`, `--verbose` or any other
  option; the requirements ask for one line.
- Do not test the exact progress text or its refresh cadence; the phase adds no test function.
- No pixel, sampling, camera, scene or material change. The same options must produce the same
  image bytes; do not add jitter or randomness.
- Keep one render path: `render` stays the only scene render and `run` the only writer caller. Do
  not add a second rendering loop or a callback indirection.
- Fail loudly: a failed progress write propagates through `io::Result`; do not swallow it with
  `let _ =`, `unwrap_or` or a default.
- No `unsafe`, no threads and no new dependency; `Cargo.toml` is untouched.
- No `allow(dead_code)`; every new parameter and variable is used.
- Do not edit `AGENT-INSTRUCTIONS/LOCAL/gates.md`, `docs/requirements.md`, `README.md`,
  `Cargo.toml`, `Cargo.lock`, `.gitignore` or any `AGENT-INSTRUCTIONS/` file outside
  `AGENT-INSTRUCTIONS/PLANS/plan-c/`.
- No history, plan id or phase id in source comments.

**Tests:**
- Changed: `src/main.rs` - `the_center_pixel_shows_the_sphere_facing_the_camera` and
  `the_top_row_is_sky`: call `render(200, 100, 16, &mut io::sink())` and unwrap; assertions
  unchanged.
- New: none. Deleted: none. The phase adds 0 test functions, changes 2 and deletes 0; this is the
  whole budget. The acceptance step below is what proves the progress line.
- Fast gate, run from the worktree (cargo is not on `PATH`, so use `~/.cargo/bin/cargo`):
  `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build`,
  `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image, required because the render loop changes. Run the command from
  `AGENT-INSTRUCTIONS/LOCAL/gates.md`; the image must open and look the same as before. Agent
  generation: not affected (no `SUBAGENTS/` or model assignment change).
- Slow gate (>2 minutes): none. The default 400 by 200 at 16 samples renders in well under a second
  in release mode.

**Acceptance test:**
- **Executor:** agent.
1. Before editing, on the base revision, build and render a reference image from the worktree
   root: `~/.cargo/bin/cargo build --release`, then
   `./target/release/toy-raytracer --width 80 --height 40 --samples 4 --output /tmp/opencode/progress-before.png`.
   Expect exit 0 and the file.
2. Apply the change, rebuild with `~/.cargo/bin/cargo build --release`, then run the same render
   from the built binary so only the program's own output is captured:
   `./target/release/toy-raytracer --width 80 --height 40 --samples 4 --output /tmp/opencode/progress-after.png > /tmp/opencode/progress-stdout.txt 2> /tmp/opencode/progress-stderr.txt`.
   Expect exit 0.
3. Read `/tmp/opencode/progress-stdout.txt`: it is empty (no image bytes and no text on standard
   output).
4. Read `/tmp/opencode/progress-stderr.txt` (for example `od -c`): it holds 40 carriage-return
   updates, from `1/40` through `40/40`, and ends with a newline after `40/40`. The updates overwrite
   one line rather than printing 40 separate lines.
5. `cmp /tmp/opencode/progress-before.png /tmp/opencode/progress-after.png`: the command exits 0
   with no output, so the two files are byte-identical and the image is unchanged.
6. Open `/tmp/opencode/progress-after.png` with the image reader: the same 80 by 40 sphere over the
   sky gradient, not blank or corrupt.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied for `minimal`, plus
      the fast gate and the rendered-image gate this phase states.
- [ ] A render writes row-share updates to standard error only, overwriting one line, and the final
      line is newline-terminated.
- [ ] Standard output stays empty and the image file holds exactly the bytes it held before the
      change for identical options.
- [ ] Both adapted unit tests pass; no test function was added.
- [ ] Test budget respected (REPO-RULES §3a): 0 added, 2 changed, 0 deleted; the receipt reports
      those counts. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate from
      `AGENT-INSTRUCTIONS/BUILDING/VERIFICATION-COMMITS-DEPLOY.md` §1 pass; no slow gate applies.
- [ ] `docs/requirements.md`, `README.md` and `AGENT-INSTRUCTIONS/LOCAL/gates.md` are unchanged;
      item 13 already describes the behaviour.
- [ ] Safety commit on branch `plan-c`.
- [ ] Revision-bound verification receipt exists; the agent-run acceptance steps have passing
      evidence.
- [ ] On passing evidence: compress this file into `phases/done/C3-progress-line.md` (frozen contract
      only) and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: after C3 only the closing survey and
      release rows remain, so report readiness instead of detailing another phase.

**Exit:** while rendering, the program shows the share of rows finished on standard error as one
updating line, the finished line is terminated, standard output carries nothing, and the image bytes
are unchanged for identical options.
