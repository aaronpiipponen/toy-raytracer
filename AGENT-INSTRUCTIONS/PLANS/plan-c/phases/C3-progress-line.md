## Phase C3 - Progress line

**Status:** active.
**Depends on:** C1 (the render loop, the `Settings` value and the command line it leaves).
**Scope:** report the share of rows finished on standard error while rendering, updating one line
instead of printing a new line per row, and terminate the line when the last row ends. No pixel,
sampling, scene, option or documentation change.
**Gate level:** standard - `render` gains standard-error output and an `io::Result` return, so the
render loop's runtime behavior and its caller change. The rendered-image conditional gate covers the
render-loop seam. No durable state, no trust boundary, no migration.
**Simplicity statement:** one integer percentage is written per row on one line and one newline
follows the final row. There is no throttling, timer, terminal detection, `--quiet` option, flush
schedule or progress for the image writing step, and no new test function. A failed progress write
ends the render with the existing status-1 error path instead of being swallowed.

**Current state (verified):**
- `src/main.rs:1` - module header says the program renders a fixed scene and writes it to a file as
  a PNG or PPM image.
- `src/main.rs:14` - `use std::io::{self, Write};` is already in scope, so `write!` and `writeln!`
  need no new import.
- `src/main.rs:64-81` - `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`
  builds the scene and camera, iterates `for row in (0..height).rev()`, then `for column in 0..width`,
  builds the pixel's single ray, averages `ray_colour` over `samples`, and pushes `colour / samples
  as f64`. The function performs no I/O and writes nothing to standard output or standard error.
- `src/main.rs:60-63` - the doc comment is `/// Return every pixel's colour, row by row from the
  top.` followed by a paragraph saying each pixel averages the same ray over `samples` samples
  because the ray is not jittered.
- `src/main.rs:185-194` - `fn run(settings: &Settings) -> io::Result<()>` calls `render` at line 187,
  builds the bytes with `png::write_png` or `write_ppm`, then writes them with one `fs::write`.
- `src/main.rs:196-211` - `fn main()` already prints `error: {error}` to standard error and exits 1
  when `run` returns an error, and prints the usage and exits 2 for a bad command line.
- `src/main.rs:213-229` - the two unit tests call `render(200, 100, 16)` at lines 219 and 226 and
  index the returned pixels.
- No other module calls `render`. `grep` over `*.rs` finds only `run` and the two tests.
- `docs/requirements.md:41` - item 13 already states that a progress line on standard error shows the
  share of rows done while rendering. `README.md` shows the run example and needs no change.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C1-png-writer-and-command-line.md` - the frozen C1 contract
  this phase builds on.

**Read first (do not invent):**
- `src/main.rs` - the whole file. Every signature and line above is read from it.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C1-png-writer-and-command-line.md` - the frozen command-line,
  writer and render contract.
- `docs/requirements.md` item 13 - the required progress behavior. Items 11 and 12 must stay true.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the rendered-image gate command this phase runs. The file is
  read only, never edited.

**Build plan:**

1. `src/main.rs`, `render` - change the signature and add the progress writes:
   - Before: `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`
   - After: `fn render(width: usize, height: usize, samples: usize) -> io::Result<Vec<Colour>>`
   - Before the outer loop add `let mut progress = io::stderr();`.
   - Leave the scene, camera, ray, sample loop and pixel calculation exactly as they are.
   - After the inner column loop, inside the outer loop, add:
     ```rust
     let done = height - row;
     write!(progress, "\r{}%", done * 100 / height)?;
     ```
     `row` counts down from `height - 1`, so `done` runs from 1 to `height` and the last write shows
     `100%`. One carriage return per row overwrites the same line.
   - After the outer loop add `writeln!(progress)?;` so the finished line is terminated.
   - Return `Ok(pixels)`.
   - `io::stderr()` is unbuffered, so each write reaches the terminal without an explicit flush.
     Do not add a flush call and do not collect progress bytes in a buffer.
2. `src/main.rs`, `render` doc comment - keep the first sentence and the sample-average paragraph,
   and add one sentence stating that the share of rows finished is written to standard error as each
   row ends.
3. `src/main.rs:187`, `run` - propagate the new result:
   - Before: `let pixels = render(settings.width, settings.height, settings.samples);`
   - After: `let pixels = render(settings.width, settings.height, settings.samples)?;`
   The rest of `run` is unchanged, and `run` stays the only place that writes the image.
4. `src/main.rs:219` and `src/main.rs:226`, the two unit tests - adapt to the result:
   - `let pixels = render(200, 100, 16).expect("render the scene");`
   No assertion changes. The tests keep reading the centre pixel and pixel 0.
5. No other file changes. `README.md`, `docs/requirements.md`,
   `AGENT-INSTRUCTIONS/LOCAL/gates.md`, `Cargo.toml`, `Cargo.lock` and `.gitignore` are untouched.

**Callers / wiring to update:**
- `src/main.rs:187` - the only production caller, `run`, adds `?` to the `render` call.
- `src/main.rs:219` and `src/main.rs:226` - the two test callers add `.expect("render the scene")`.
- No other caller exists. `render` keeps its three arguments and its row order, so no index
  arithmetic changes.

**Config / schema / migrations:**
- None. No configuration file, schema, migration or new option.
- Retained records and their named consumer/owner: none. The progress line is transient standard
  error output and is never stored, logged or written into the image.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: `render` returns `io::Result<Vec<Colour>` and writes the row share to
  standard error, `run` propagates the result, and the two unit tests adapt.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not write progress to standard output or into the image file. Standard output stays empty, and
  only `run` writes the image.
- Do not change pixels, the sample loop, the scene, the camera, `to_byte`, the PNG writer or the PPM
  writer. The same options must produce exactly the bytes C1 produces.
- Do not add a timing, throttling, refresh-interval or verbosity option, and do not detect whether
  standard error is a terminal.
- Do not test the progress wording, the percentage values or the refresh cadence, and do not add a
  test function. The rendered-image gate observes the line. The test budget stays 0 added, 2 changed,
  0 deleted.
- Do not ignore or swallow a failed progress write. The `?` propagates it through `run` to the
  existing status-1 error path.
- Do not add a second render path, a callback parameter or a progress sink parameter. `render` writes
  to `io::stderr()` directly.
- Do not change the command-line behavior, the usage line, the exit codes or the default values.
- No dependency, no `unsafe` and no threads. Rendering stays single-threaded.
- No history, plan id or phase id in source comments.
- Do not touch `docs/requirements.md`, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md`,
  `Cargo.toml`, `Cargo.lock` or `.gitignore`.

**Tests:**
- New: none. The progress line is observed by the rendered-image gate, and its wording and cadence
  are not asserted.
- Changed: `src/main.rs` - `the_center_pixel_shows_the_sphere_facing_the_camera` and
  `the_top_row_is_sky`: call `render(200, 100, 16).expect("render the scene")` and keep the existing
  assertions.
- Deleted: none. Budget: 0 new test functions, 2 changed, 0 deleted.
- Fast gate, run from the worktree (cargo is not on `PATH` here, so `~/.cargo/bin/cargo`):
  `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo clippy --all-targets --
  -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image, required because the render loop changes.
  1. Before editing, render a reference with the C1 head (commit `55517b0`):
     `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output
     /tmp/opencode/before.png > /tmp/opencode/before.out 2> /tmp/opencode/before.err` and confirm
     `before.out` and `before.err` are both empty.
  2. After the change, run the same command with `/tmp/opencode/after.png`, `after.out` and
     `after.err`. `after.out` is empty. `after.err` is non-empty, contains carriage returns between
     the percentages and ends with a newline. `cmp /tmp/opencode/before.png /tmp/opencode/after.png`
     reports no difference.
  3. Open `/tmp/opencode/after.png` with the image reader and confirm the 80 by 40 sphere over the
     sky gradient.
  Agent generation: not affected.
- Slow gate (>2 minutes): none. The default 400 by 200 at 16 samples renders in well under a second
  in release mode.

**User test (acceptance):**
- **Executor:** not required.
- Not required - the rendered-image gate above proves acceptance: it observes the progress line on
  standard error, opens the PNG, and compares its bytes with the C1 render for the same options.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (standard) are satisfied.
- [ ] `render` writes one `\r<percent>%` line per row to standard error, ends it with a newline, and
      returns `io::Result<Vec<Colour>>`; `run` propagates the result.
- [ ] Standard output is empty and the image file contains no progress text.
- [ ] The rendered image for identical options is byte-for-byte what commit `55517b0` produces.
- [ ] A small render through the real command line shows the progress line on standard error, and
      the PNG opens at the requested size.
- [ ] `docs/requirements.md`, `README.md` and `AGENT-INSTRUCTIONS/LOCAL/gates.md` are unchanged, and
      requirement 13 is already true of the new behavior.
- [ ] Named tests pass, including the two adapted unit tests, and no test asserts progress text or
      cadence.
- [ ] Test budget respected: 0 test functions added, 2 changed, 0 deleted; the receipt reports those
      counts.
- [ ] Fast phase gate and the rendered-image conditional gate from
      `AGENT-INSTRUCTIONS/BUILDING/VERIFICATION-COMMITS-DEPLOY.md` §1 pass; no slow gate applies.
- [ ] Safety commit on branch `plan-c`.
- [ ] Revision-bound verification receipt exists; the rendered-image gate carries the acceptance
      evidence, and no separate acceptance is required.
- [ ] On passing evidence: compress this file into `done/C3-progress-line.md` (frozen contract only)
      and flip the `full-plan.md` status row to `done`.

**Exit:** a render shows its row share on standard error while it runs, the finished line is
terminated, the image bytes are unchanged for identical options, and a failed progress write reaches
the existing status-1 error path.
