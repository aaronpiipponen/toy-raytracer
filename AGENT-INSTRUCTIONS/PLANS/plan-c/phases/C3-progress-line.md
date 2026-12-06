## Phase C3 - Progress line

**Status:** active.
**Depends on:** C1 (done): `src/main.rs` holds the resolved `Settings`, `parse_args`, `resolve_format`, `run`, and `render` with the sample count.
**Scope:** while rendering, report the share of finished rows on standard error on one overwriting line, and terminate the line when rendering finishes. No change to pixels, sampling, the scene, the image format or the command-line options.
**Gate level:** standard - the render loop gains user-visible standard-error output, so a runtime behaviour changes even though no configuration, durable state or trust boundary is involved. `minimal` is not available because behaviour changes.
**Simplicity statement:** no percentage bar, no elapsed time, no estimate, no throttling, no `--quiet` or progress option, and no stored log. The progress line is transient standard-error output, written once per finished row and overwritten in place. A failed progress write propagates as an error instead of being ignored. No legacy or defensive code is added or deleted.

**Current state (verified):**
- `src/main.rs:1` - the module header says the program renders a fixed scene and writes it to a file as a PNG or PPM image.
- `src/main.rs:13-15` - imports include `use std::io::{self, Write};`, so `Write`, `write!` and `flush` are already in scope.
- `src/main.rs:60-78` - `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` loops `for row in (0..height).rev()` and then `for column in 0..width`, averages `samples` identical rays per pixel and returns `pixels`. It writes no output.
- `src/main.rs:176-184` - `fn run(settings: &Settings) -> io::Result<()>` calls `render(settings.width, settings.height, settings.samples)`, builds the bytes in a `Vec<u8>` and calls `fs::write`.
- `src/main.rs:186-201` - `fn main()` calls `parse_args` and `run`; nothing is written to standard error on success.
- `src/main.rs:207-219` - the two unit tests call `render(..., 16)` and read the returned pixels.
- `src/main.rs:61` is the only non-test `render` caller: `run` at line 177. Grep over `*.rs` finds no other caller.
- `tests/cli.rs:8-25` - `ScratchDir` creates and removes a temporary directory.
- `tests/cli.rs:27-36` - `fn run(args: &[&str]) -> std::process::Output` and `fn stderr(output: &std::process::Output) -> String` helpers exist and are reused by the new test.
- `tests/cli.rs:38-181` - the three integration tests run the binary at 8 by 4 with one sample. None asserts that standard error is empty, so a progress line does not break them.
- `docs/requirements.md:41` - item 13 requires a progress line on standard error showing the share of rows done while rendering.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md:30` - the rendered-image gate is required when the render loop changes. Lines 33-37 give its command. The stale fallback sentence at line 39 stays: the file is shared by every worktree and its removal is a release item in the plan's `docs-pass.md`.
- `README.md:5-8` - the run example stays accurate with progress on standard error; it needs no edit.

**Read first (do not invent):**
- `src/main.rs` - the whole file, in particular `render`, `run`, `main` and the unit tests named above.
- `tests/cli.rs` - `ScratchDir`, `run` and `stderr`, which the new test reuses.
- `docs/requirements.md` item 13 - the required progress behaviour.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the rendered-image gate command this phase runs; read only, never edited.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/done/C1-png-writer-and-command-line.md` - the C1 contract this phase builds on.

**Build plan:**

1. `src/main.rs`, `render` - change the signature and write the progress line from the render loop:
   - Before: `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`
   - After: `fn render(width: usize, height: usize, samples: usize, progress: &mut impl Write) -> io::Result<Vec<Colour>>`
   - Keep the two existing loops and the per-pixel sampling exactly as they are. Add `let mut completed = 0;` before the outer loop. After the inner loop finishes one row, add `completed += 1;`, then `write!(progress, "\r{completed}/{height} rows")?;` and `progress.flush()?;`.
   - After the outer loop, terminate the line with `writeln!(progress)?;` and return `Ok(pixels)`.
   - Update the doc comment to state the side effect, for example: ``/// Every pixel's colour, row by row from the top. Each pixel averages `samples` rays. Writes the finished row count to `progress` after each row.``
   - The `\r` overwrites the same line, so only the final `\n` ends it.

2. `src/main.rs`, `run` - supply standard error as the progress writer:
   - Replace `let pixels = render(settings.width, settings.height, settings.samples);` with:
     `let mut progress = io::stderr().lock();`
     `let pixels = render(settings.width, settings.height, settings.samples, &mut progress)?;`
   - Leave the byte building and `fs::write` unchanged. The `?` propagates a progress write error through `run`.
   - `main` needs no change: its existing `run` error branch prints the error and exits with status 1.

3. `src/main.rs`, unit tests in `mod tests` - adapt the two calls to the new signature:
   - `the_center_pixel_shows_the_sphere_facing_the_camera`: `let pixels = render(width, height, 16, &mut io::sink()).expect("render");`
   - `the_top_row_is_sky`: `let pixels = render(200, 100, 16, &mut io::sink()).expect("render");`
   - Keep every existing assertion unchanged.

4. `tests/cli.rs` - add the one new integration test described in `Tests` below. Reuse the existing `ScratchDir`, `run` and `stderr` helpers. Do not touch the three existing tests.

5. `README.md`, `docs/requirements.md` - no edit. Item 13 already states the progress line, the README run example remains correct, and no documentation page becomes wrong.

**Callers / wiring to update:**
- `src/main.rs:177` - `run` is the only non-test caller of `render`; it passes `&mut io::stderr().lock()` as the progress writer.
- `src/main.rs:210` and `src/main.rs:217` - the two unit tests pass `&mut io::sink()` and unwrap the result.
- `src/main.rs:186-201` - `main` is unchanged: `run` still returns `io::Result<()>`, so its existing error branch handles a progress failure.
- No other module calls `render` (grep over `*.rs` finds only the two tests and `run`).

**Config / schema / migrations:**
- None. No configuration key, schema or migration is added or changed.
- Retained records and their named consumer/owner: none. The progress line is transient standard-error output and is not stored, logged or added to the image.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: `render` gains the progress writer and returns `io::Result`, `run` passes the locked standard error, and the two unit tests pass a sink.
- `tests/cli.rs` - changed: one new integration test for the progress line; existing tests and helpers are untouched apart from the new test.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Progress goes only to standard error. Standard output stays empty on a successful render and no progress byte enters the image file.
- No change to pixel values, sampling, jitter, the scene, the camera or the materials. `render` still averages `samples` identical unjittered rays, so the same options produce the same image bytes.
- Do not silence a progress write error with `let _ =`, `unwrap_or` or an ignored result. Propagate it with `?` so `run` and `main` fail loudly.
- No second render path and no separate progress function that duplicates the loop. The progress write lives in the one render loop.
- No timing, throttling, percentage bar, elapsed time, ETA, verbosity or `--quiet`/`--progress` option. No stored log, record or file.
- No dependency, no `unsafe`, no threads and no new module.
- Do not test the exact progress wording or its refresh cadence. Do not assert that standard error is empty on a successful render.
- Do not edit `AGENT-INSTRUCTIONS/LOCAL/gates.md`. Its stale fallback sentence is the release item recorded in `docs-pass.md`.
- No history, plan id or phase id in source comments, test names or the README.
- Do not touch `docs/requirements.md`, `Cargo.toml`, `Cargo.lock`, `.gitignore` or any file outside `src/main.rs` and `tests/cli.rs` except the plan's own records.

**Tests:**
- New: `tests/cli.rs` - `reports_row_progress_on_standard_error_only`: run the binary with `--width 8 --height 4 --samples 1 --output <dir>/progress.png`; assert exit success, `stdout` empty, `stderr` non-empty after trimming, `stderr` ends with `\n`, and `stderr` contains exactly one `\n` in total, which proves the rows share one overwritten line instead of one line per row. Do not assert the progress wording or per-row refreshes.
- Changed: `src/main.rs` - `the_center_pixel_shows_the_sphere_facing_the_camera` and `the_top_row_is_sky` pass `&mut io::sink()` as the progress writer; their assertions are unchanged.
- Budget: 1 new test function, 2 changed, 0 deleted, so 1 added against the phase maximum of 3. Do not add another test.
- Targeted tests first: `~/.cargo/bin/cargo test --test cli reports_row_progress_on_standard_error_only`, then `~/.cargo/bin/cargo test`.
- Fast gate from the worktree (cargo is not on `PATH` here): `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image, required because the render loop changes. Before editing, capture the pre-change image with `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/c3-before.png`. After the change, run the same command to `/tmp/opencode/c3-after.png`, observe the progress line on standard error, and prove the pixels are unchanged with `cmp /tmp/opencode/c3-before.png /tmp/opencode/c3-after.png`, which must report no difference. Open `/tmp/opencode/c3-after.png` with the image reader and confirm it shows the sphere and the blue-to-white sky at 80 by 40. Agent generation: not affected.
- Slow gate (>2 minutes): none. An 80 by 40 render at 4 samples finishes in well under a second in release mode.

**User test (acceptance):**
- **Executor:** agent.
- Not required as a separate manual test: the rendered-image gate and the new integration test are the acceptance evidence.
1. Run `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/accept-c3.png`. Expect exit status 0 and standard output empty.
2. While it runs, expect standard error to show one line that updates as rows finish, ending with the final row count and a newline. After the process exits, the line is terminated, not left open.
3. Open `/tmp/opencode/accept-c3.png` with the image reader. Expect the same 80 by 40 sphere and sky as before the phase, not a corrupt or blank image.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (standard) are satisfied.
- [ ] A render reports the finished row share on standard error while it runs, overwriting one line, and terminates that line when finished.
- [ ] Standard output is empty on a successful render and the image file contains no progress text.
- [ ] `cmp` reports the pre-change and post-change images at the same options as identical, and the PNG opens showing the sphere and sky.
- [ ] `render` still averages `samples` unjittered rays per pixel; the scene, camera and materials are unchanged.
- [ ] Named tests pass: the new `reports_row_progress_on_standard_error_only` and the two adapted unit tests.
- [ ] Test budget respected: exactly 1 test function added, 2 changed, 0 deleted; the receipt reports those counts. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate from `AGENT-INSTRUCTIONS/BUILDING/VERIFICATION-COMMITS-DEPLOY.md` §1 pass; no slow gate applies.
- [ ] `README.md` and `docs/requirements.md` are accurate and unchanged; no named `docs/` page is stale.
- [ ] `AGENT-INSTRUCTIONS/LOCAL/gates.md` is unchanged.
- [ ] Safety commit on branch `plan-c`.
- [ ] Revision-bound verification receipt exists; the agent-run `User test` steps have passing evidence.
- [ ] On passing evidence: compress this file into `done/C3-progress-line.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote Z1 and detail it, unless a user gate or the end of the plan stops it.

**Exit:** an 80 by 40 render shows the share of finished rows on one overwriting standard-error line, the line ends with a newline when rendering finishes, standard output stays empty, and the image bytes equal the pre-change render for the same options.
