## Phase C3 - Progress line

**Status:** active.
**Depends on:** C1 (frozen contract in `done/C1-png-writer-and-command-line.md`).
**Scope:** report the share of rows done on standard error while rendering, updating one line and
terminating it after the last row. No other output and no image change.
**Gate level:** standard - the change alters what the binary writes to standard error during
rendering, so the minimal level's behaviour-neutral condition does not hold. The risk stays inside
one function and its caller in one binary: no durable state, no trust boundary, no migration.
**Simplicity statement:** one integer percentage per row, each update preceded by a carriage
return, then one newline. No spinner, elapsed time, rate, estimate, throttle, terminal-width check
or is-a-terminal check, no `--quiet`, no buffer, no thread and no explicit flush, because the
standard error handle is unbuffered. The phase deletes nothing.

**Current state (verified):**
- `src/main.rs:61` - `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` builds
  the scene and camera, runs the outer loop `for row in (0..height).rev()` at line 65, and pushes
  one averaged colour per pixel. It writes nothing.
- `src/main.rs:65` - the outer loop runs from `height - 1` down to 0. `Camera::ray` reads `v` in
  0..=1 from the lower left (`src/camera.rs:30-35`), so the first completed row is the image's top
  row and the returned vector is ordered top row first. Do not reverse this order.
- `src/main.rs:74` - `pixels.push(colour / samples as f64);` closes the innermost loop body, so one
  outer iteration ends exactly one completed row.
- `src/main.rs:186-187` - `fn run(settings: &Settings) -> io::Result<()>` calls
  `render(settings.width, settings.height, settings.samples)`, then builds the image bytes and
  writes the file.
- `src/main.rs:14` - `use std::io::{self, Write};` already provides `io`, `Write`, `write!` and
  `writeln!`.
- `src/main.rs:216-228` - the two unit tests call `render(200, 100, 16)` and read returned pixels.
- `src/main.rs:206-209` - `main` prints an `io::Error` from `run` to standard error and exits with
  status 1, so a failed progress write is reported instead of ignored.
- `tests/cli.rs:34-39` - `fn run(args: &[&str]) -> Output` runs the built binary through
  `Command::output()`, which captures `stdout` and `stderr` separately.
- `tests/cli.rs:9-31` - `ScratchDir` creates and removes a temporary output directory.
- `tests/cli.rs:178-285` - the three existing tests never assert that standard error is empty. The
  rejection test at line 229 already expects non-empty standard error for bad input.

**Read first (do not invent):**
- `src/main.rs` - the whole file: `render` at line 61, `run` at line 186, `main` at line 196 and the
  two unit tests at line 216.
- `src/camera.rs` - `ray(&self, u: f64, v: f64)` documents that `v` runs 0..=1 from the lower left,
  which fixes the row order.
- `tests/cli.rs` - the `run` and `ScratchDir` helpers and the existing test shape.
- `docs/requirements.md` item 13 - the progress line on standard error showing the share of rows
  done. It already describes this behaviour, so the page stays unchanged.
- `done/C1-png-writer-and-command-line.md` - the frozen C1 contract this phase builds on.

**Build plan:**

1. `src/main.rs:61` - `render` gains the progress writer and reports one row:
   - Before: `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`
   - After:
     ```rust
     fn render(
         width: usize,
         height: usize,
         samples: usize,
         progress: &mut impl Write,
     ) -> io::Result<Vec<Colour>>
     ```
   - Keep the body's scene, camera, sample loop and pixel indexing unchanged. Change the outer loop
     to `for (done, row) in (0..height).rev().enumerate() {` and, after the inner column loop and
     still inside the outer loop body, add:
     ```rust
     let percent = (done + 1) * 100 / height;
     write!(progress, "\rrendering {percent}%")?;
     ```
   - After both loops and before returning, write the terminating newline and return the pixels:
     ```rust
     writeln!(progress)?;
     Ok(pixels)
     ```
   - Doc comment becomes:
     ```rust
     /// Every pixel's colour, each the average of `samples` rays, row by row from the top.
     /// Reports the share of rows done to `progress` and ends that line after the last row.
     ```
   - The standard error handle is unbuffered, so each `write!` reaches it immediately. Do not add a
     flush call.

2. `src/main.rs:186` - `run` passes standard error to the render loop and propagates a write
   failure:
   ```rust
   let stderr = io::stderr();
   let pixels = render(
       settings.width,
       settings.height,
       settings.samples,
       &mut stderr.lock(),
   )?;
   ```
   The rest of `run` is unchanged.

3. `src/main.rs:218` and `src/main.rs:225` - the two unit tests pass a sink, so the test run emits
   no progress:
   ```rust
   let pixels = render(200, 100, 16, &mut io::sink()).expect("render");
   ```
   Keep each test's assertions unchanged.

4. `tests/cli.rs` - add the one new test described under `Tests`, after the existing format test.
   Reuse `ScratchDir` and `run` unchanged.

5. Docs - no page changes. `docs/requirements.md` item 13 already states the progress line, and
   `README.md` shows only the run command. Do not edit either file.

**Callers / wiring to update:**
- `src/main.rs:187` - `run` is the only caller of `render` in product code and passes
  `&mut stderr.lock()`.
- `src/main.rs:218` and `src/main.rs:225` - the only two other callers, both tests, pass
  `&mut io::sink()`.
- `grep -rn "render(" src/` finds no caller outside `src/main.rs`.
- No other module reads `render`'s return value or its new `io::Error`.

**Config / schema / migrations:**
- No configuration, schema or migration. No option is added or changed.
- Retained records and their named consumer/owner: none. The progress line is emitted to standard
  error and stored nowhere.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: `render` takes a progress writer, reports each row and returns
  `io::Result`, `run` passes standard error, and the two unit tests pass a sink.
- `tests/cli.rs` - changed: one new test for the progress line on standard error and a clean
  standard output.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- The progress line goes only to the writer `run` passes, which is standard error. It never reaches
  standard output and never enters the image bytes.
- One line: every update starts with `\r`, and the line ends with exactly one newline after the
  last row.
- No spinner, elapsed time, rate, estimate, throttle, is-a-terminal check, buffer, thread or
  explicit flush, and no `--quiet` or other option.
- Do not change the row iteration order, the pixel values, the sample loop, the scene, the camera
  or any material. The same options must write the same image bytes.
- Do not test the progress text or its refresh cadence. The one test checks only that standard
  error is non-empty and newline-terminated while standard output stays empty.
- No dependency, no `unsafe`, no `allow(dead_code)`, no second output path.
- Do not edit `docs/requirements.md`, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md`,
  `Cargo.toml`, `Cargo.lock` or `.gitignore`.
- No history, plan id or phase id in source comments, test names or the README.

**Tests:**
- New: `tests/cli.rs` - `reports_progress_on_standard_error_and_keeps_standard_output_empty`:
  run the binary with `--width 8 --height 4 --samples 1 --output <dir>/progress.png`, assert the
  run succeeds, `stdout` is empty, `stderr` is non-empty and its last byte is `\n`, and the output
  file exists. Do not assert the text, the number of updates or their cadence.
- Changed: `src/main.rs` - `the_center_pixel_shows_the_sphere_facing_the_camera` and
  `the_top_row_is_sky`: add `&mut io::sink()` and `.expect("render")` to the `render` call, with no
  assertion changes.
- Deleted: none. Budget: 1 added, 2 changed, 0 deleted. Helpers in `tests/cli.rs` stay unchanged
  and are not test functions.
- Fast gate, run from the worktree (cargo is not on `PATH`, so `~/.cargo/bin/cargo`):
  `~/.cargo/bin/cargo test --test cli`, `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build`,
  `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gate: rendered image, required because the render loop changes. Before editing, at
  the current head, run `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4
  --output /tmp/opencode/c3-before.png` and the same command with `--output
  /tmp/opencode/c3-before.ppm`. After the change, run both again into `c3-after.png` and
  `c3-after.ppm`, then `cmp` each pair. Expect identical bytes in both formats. Agent generation:
  not affected, no agent file or model assignment changes.
- Slow gate (>2 minutes): none. An 80 by 40 render at 4 samples finishes in under a second.

**User test (acceptance):**
- **Executor:** agent.
- Not a separate manual test: the rendered-image gate above is the acceptance step.
1. Run `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output
   /tmp/opencode/c3-progress.png 2>/tmp/opencode/c3-progress.stderr`. Expect exit status 0, empty
   standard output, and a `c3-progress.stderr` whose updates end at 100 percent and whose last byte
   is a newline.
2. Run `cmp /tmp/opencode/c3-before.png /tmp/opencode/c3-after.png` and `cmp
   /tmp/opencode/c3-before.ppm /tmp/opencode/c3-after.ppm`. Expect no difference.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (standard) are satisfied.
- [ ] A render reports its row share on standard error while rows finish, as one
      carriage-return-updated line that ends with a newline.
- [ ] Standard output carries nothing on a successful run, and the image file bytes are identical
      to the same options before the change in both PNG and PPM.
- [ ] The row order, pixel values and sample loop are unchanged.
- [ ] Named tests pass, including the new progress test and the two adapted unit tests.
- [ ] Test budget respected: exactly 1 test function added, 2 changed, 0 deleted; the receipt
      reports those counts. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate pass; no slow gate applies.
- [ ] `docs/requirements.md` item 13 still describes the line accurately, no other `docs/` page
      changes, and `README.md` and `AGENT-INSTRUCTIONS/LOCAL/gates.md` are unchanged.
- [ ] Safety commit on branch `plan-c`.
- [ ] Revision-bound verification receipt exists; the agent-run `User test` steps have passing
      evidence.
- [ ] On passing evidence: compress this file into `done/C3-progress-line.md` (frozen contract only)
      and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote Z1 and detail it, unless a user
      gate or the end of the plan stops it.

**Exit:** a render reports its row share on standard error as rows finish, ends that line with a
newline, and writes the same image bytes as before for the same options.
