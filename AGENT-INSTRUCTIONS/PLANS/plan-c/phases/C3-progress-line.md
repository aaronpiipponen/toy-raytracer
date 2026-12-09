## Phase C3 - Progress line

**Status:** active.
**Depends on:** C1 (it consumes the render loop and the resolved settings C1 leaves).
**Scope:** while rendering, report the share of rows done on standard error as one line that is
overwritten in place and terminated when rendering finishes. The image bytes stay exactly what they
are for the same options. No progress on standard output, no progress inside the image file, no new
option, no throttle and no timer.
**Gate level:** standard - the phase adds runtime output on standard error and changes the render
loop's signature, so the fast gate and the rendered-image check are required. No durable state, no
trust boundary and no migration.
**Simplicity statement:** one carriage-return line on `io::stderr()` updated after each row, with a
final newline. There is no percentage rounding, no refresh throttle, no timer, no `--quiet`,
`--verbose` or `--progress` option, no buffering layer, and no separate progress struct or callback
type. A failed progress write propagates through the existing `io::Result` path instead of being
swallowed. The progress text and refresh cadence are not tested.

**Current state (verified):**
- `src/main.rs:14` - `use std::io::{self, Write};` already imports `io` and the `Write` trait.
- `src/main.rs:60-78` - `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` builds
  the scene and camera, then loops `for row in (0..height).rev()` at line 65 and
  `for column in 0..width` at line 66, pushing one averaged colour per pixel. It writes nothing.
- `src/main.rs:67-68` - the pixel centre is `u = column / (width - 1)` and `v = row / (height - 1)`.
- `src/main.rs:69-74` - the ray is built once and `ray_colour(&ray, &world)` is added `samples` times,
  then divided by `samples as f64`.
- `src/main.rs:182-190` - `fn run(settings: &Settings) -> io::Result<()>` calls
  `render(settings.width, settings.height, settings.samples)` at line 183, builds the image bytes in
  memory and calls `fs::write(&settings.output, bytes)`.
- `src/main.rs:192-207` - `fn main()` parses the arguments and, on a `run` error, prints
  `error: {error}` on standard error and exits with status 1.
- `src/main.rs:213-224` - the two existing tests
  `the_center_pixel_shows_the_sphere_facing_the_camera` and `the_top_row_is_sky` call
  `render(200, 100, 16)` and read pixels from the returned `Vec<Colour>`.
- `std::io::stderr()` is unbuffered, so a write to it reaches the terminal without an explicit flush.
  The explicit flush below keeps the line visible on any handle the caller passes.
- `docs/requirements.md` item 13 - the progress line on standard error is already the stated
  behaviour, so it needs no edit. `README.md` shows the run command and does not describe standard
  error, so it needs no edit.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the rendered-image gate command is the read-only command this
  phase runs. Its stale fallback sentence stays a release item in the plan's `docs-pass.md`.
- `Cargo.toml` - empty `[dependencies]`; no crate may be added.

**Read first (do not invent):**
- `src/main.rs` - the whole file; every changed signature and line below is read from it.
- `src/png.rs` - `write_png` and `write_ppm` already produce the image bytes this phase must not change.
- `docs/requirements.md` item 13 - the progress line requirement.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the rendered-image gate command, read only, never edited.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/phases/done/C1-png-writer-and-command-line.md` - the frozen
  `render`, `Settings`, `run` and format contracts this phase builds on.
- `Cargo.toml` - confirmation that no dependency may be added.

**Build plan:**

1. `src/main.rs`, `render` - add a progress writer and fallible output:
   - Before: `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`
   - After: `fn render(width: usize, height: usize, samples: usize, progress: &mut impl Write) -> io::Result<Vec<Colour>>`
   - Before the `for row in (0..height).rev()` loop, add `let mut rows_done = 0;`.
   - After the inner column loop closes and before the row loop's closing brace, add:
     ```rust
     rows_done += 1;
     write!(progress, "\rrendering: {rows_done}/{height} rows")?;
     progress.flush()?;
     ```
   - After the row loop, add `writeln!(progress)?;` so the line is terminated, then return
     `Ok(pixels)` instead of `pixels`.
   - `Write` and `io` are already imported at line 14. Do not add an import.
2. `src/main.rs`, `render` doc comment - change it to state that each pixel averages `samples` rays
   and that completed rows are reported to `progress` as they finish. Keep it one sentence.
3. `src/main.rs`, `run` - pass the standard-error handle to `render` and propagate its result:
   - Before: `let pixels = render(settings.width, settings.height, settings.samples);`
   - After:
     ```rust
     let mut progress = io::stderr();
     let pixels = render(
         settings.width,
         settings.height,
         settings.samples,
         &mut progress,
     )?;
     ```
   - The rest of `run` is unchanged, so a failed progress write reaches `main`'s existing
     `error: {error}` branch and exit status 1.
4. `src/main.rs`, tests - adapt the two existing tests to the new signature, adding no assertion:
   - Before: `let pixels = render(200, 100, 16);`
   - After: `let pixels = render(200, 100, 16, &mut std::io::sink()).expect("rendering succeeds");`
   - Use `std::io::sink()` in both tests so the test output carries no progress line.
5. Docs - no `docs/` page, `README.md` or `AGENT-INSTRUCTIONS/LOCAL/gates.md` change. Requirement 13
   already states the progress line, the README does not describe standard error, and the gate file
   is shared read-only with its fallback sentence deferred in `docs-pass.md`.

**Callers / wiring to update:**
- `src/main.rs:183` - `run` is the only caller of `render`; it passes the new stderr writer and
  propagates the `io::Result`.
- `src/main.rs:215` and `src/main.rs:222` - the two tests call `render` with the new fourth argument
  and unwrap the result with `expect`.
- No other module calls `render`. `main` and the output writers are unchanged.

**Config / schema / migrations:**
- No configuration key, schema or migration. The progress line has no setting.
- Retained records and their named consumer/owner: none. The progress line is transient standard-error
  output and is never stored, logged or written to the image file.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: `render` gains the progress writer and `io::Result`, its doc comment
  states the averaging and row reporting, `run` passes `io::stderr()`, and the two render tests
  pass `std::io::sink()`.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Progress goes only to standard error. Standard output stays empty and the image file carries only
  image bytes.
- No new option, no `--quiet`, `--verbose` or `--progress`, no throttle, no timer and no percentage
  formatting variant. One `\r` line updated per row and a final newline.
- The image bytes are unchanged for the same options. Do not touch `ray_colour`, the pixel centre
  arithmetic, the sample loop, the scene, the camera, the materials or either output writer.
- Do not test the exact progress text or its refresh cadence; the two adapted render tests only prove
  the pixels.
- No dependency, no `unsafe`, no threads, no new randomness.
- No history, plan id or phase id in source comments.
- Do not edit `docs/requirements.md`, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md`, `Cargo.toml`,
  `Cargo.lock` or `.gitignore`.
- One render path: `main` resolves once, `run` renders once, and `render` keeps writing only to the
  writer it is given.

**Tests:**
- New/changed/deleted: `src/main.rs` - `the_center_pixel_shows_the_sphere_facing_the_camera` and
  `the_top_row_is_sky`: change the `render` call to
  `render(200, 100, 16, &mut std::io::sink()).expect("rendering succeeds")`; keep both assertions
  unchanged. No new test function and no deleted test.
- Budget: 0 new test functions, 0 deleted, 2 changed; helper functions are not test functions. This
  is the whole budget; do not add a test for the progress text or cadence.
- Fast gate: `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo test`,
  `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image, required because the render loop changes. Run
  `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output
  /tmp/opencode/progress.png`, observe the progress line on standard error, and confirm the PNG is
  valid at 80 by 40. Agent generation: not affected.
- Slow gate (>2 minutes): none. The 80 by 40 at 4 samples render and the default 400 by 200 at 16
  samples render each finish well inside the limit.

**Acceptance test:**
- **Executor:** agent.
- Not a separate manual test: the rendered-image gate plus the byte comparison below is the
  acceptance step.
1. At the C3 base revision, before any edit, run
   `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/progress-base.png`.
   Expect exit status 0 and the file `/tmp/opencode/progress-base.png`.
2. After the change, run the same options with `--output /tmp/opencode/progress.png`, redirecting
   standard output and standard error to separate files:
   `... > /tmp/opencode/progress.out 2> /tmp/opencode/progress.err`. Expect exit status 0.
3. Check `/tmp/opencode/progress.out` is empty. Check `/tmp/opencode/progress.err` holds the row
   progress: carriage-return updates of `done/total rows` that overwrite one line and end with a
   newline.
4. Run `cmp /tmp/opencode/progress-base.png /tmp/opencode/progress.png`. Expect exit status 0, so
   the image bytes are unchanged for the same options.
5. Open `/tmp/opencode/progress.png` with the image reader. Expect a valid 80 by 40 PNG showing the
   sphere over the blue-to-white sky gradient.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3 (standard) are satisfied.
- [ ] Row progress appears on standard error as one line overwritten in place, ending with a newline.
- [ ] Standard output is empty and the image file bytes match the same options before the change.
- [ ] `render` writes progress through the writer `run` passes, and a failed write reaches `main`'s
      existing error branch.
- [ ] The two adapted render tests pass; no progress-text or cadence test was added.
- [ ] Test budget respected: 0 test functions added, 2 changed, 0 deleted; the receipt reports those
      counts. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate from
      `AGENT-INSTRUCTIONS/BUILDING/VERIFICATION-COMMITS-DEPLOY.md` §1 pass; no slow gate applies.
- [ ] `docs/requirements.md`, `README.md` and `AGENT-INSTRUCTIONS/LOCAL/gates.md` are unchanged.
- [ ] Safety commit on branch `plan-c`.
- [ ] Revision-bound verification receipt exists; the agent-run acceptance steps have passing
      evidence.
- [ ] On passing evidence: compress this file into `phases/done/C3-progress-line.md` (frozen contract
      only) and flip the `full-plan.md` status row to `done`.

**Exit:** a render shows its row share on standard error while it runs, standard output stays empty,
and the image bytes are exactly what the same options produced before the change.
