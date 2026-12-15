## Phase C3 - Progress line

**Status:** active.
**Depends on:** C1 (`phases/done/C1-png-writer-and-command-line.md`).
**Scope:** while rendering, write the share of rows done to standard error on one overwritten line, and terminate that line when rendering finishes. No option, no timing, no pixel change.
**Gate level:** minimal, as the full-plan row states - one progress line in one loop, no contract, format, state or trust change. The fast gate and the rendered-image conditional gate still run, exactly as the full-plan top matter requires for every phase.
**Simplicity statement:** no verbosity, quiet, timing or throttling option, no percentage formatting beyond the row share, no flush thread or timer, and no progress in the two unit tests beyond what the one `render` call emits. A failed flush of standard error does not fail the render, because the image file is the product output and the progress line is advisory. The phase deletes nothing.

**Current state (verified):**
- `src/main.rs:64` - `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`.
- `src/main.rs:68` - the row loop is `for row in (0..height).rev()`, so the first completed row is `row == height - 1` and the last is `row == 0`. Rows are done when `done = height - row`.
- `src/main.rs:69-78` - the inner column loop builds one ray, averages `samples` identical rays, and pushes the colour. The push is the end of one row of work.
- `src/main.rs:194-202` - `fn run(settings: &Settings) -> io::Result<()>` is the only production caller of `render`, at `src/main.rs:195`.
- `src/main.rs:224-235` - the two unit tests call `render(200, 100, 16)` directly. Progress emitted by `render` reaches their standard error, which the test harness captures. No assertion reads it.
- `src/main.rs:14` - `use std::io::{self, Write};` already imports `Write`, so `io::stderr().flush()` needs no new import.
- `src/main.rs:204-218` - `main` prints errors to standard error and exits 1 or 2. A successful run currently writes nothing anywhere.
- `tests/cli.rs:158-258` - the three binary tests assert exit status, file bytes and, for rejected runs, non-empty standard error. None asserts empty standard error on success, so the progress line breaks no test.
- `docs/requirements.md:41` - item 13 already states the progress line behaviour. `README.md` shows only the run command and does not mention progress, so it stays correct.

**Read first (do not invent):**
- `src/main.rs` - the whole file. The edit is inside `render` only.
- `docs/requirements.md` item 13 - the share of rows done on standard error, nothing more.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate commands. The file is read only, never edited.

**Build plan:**

1. `src/main.rs`, `render` - report progress after each row, and terminate the line after the loop:
   - Keep the signature `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>` and the scene, camera, ray and averaging code exactly as they are.
   - After the inner column loop and before the outer loop continues, add:
     ```rust
     let done = height - row;
     eprint!("\r{done}/{height} rows");
     let _ = io::stderr().flush();
     ```
     The carriage return returns the cursor to the line start, so each update overwrites the one line. The flush puts the update on the terminal during the render instead of at exit. `height` is at least 2 from CLI validation, and the unit tests pass 100, so `done` runs from 1 to `height`.
   - After the outer row loop ends and before `pixels` is returned, add `eprintln!();` so the final `height/height rows` line is terminated and later output is not glued onto it.
   - Update the doc comment on `render` if needed to state that rendering reports the rows done on standard error. Keep it to one clause.
2. `src/main.rs`, callers - no signature change, so `run` at line 195 and the two unit tests need no edit. Do not add a progress parameter, a callback or a writer parameter.
3. Tests - no test file changes. See `Tests` below.
4. Docs - no page changes. `docs/requirements.md` item 13 already describes this behaviour, `README.md` stays correct, and `AGENT-INSTRUCTIONS/LOCAL/gates.md` is not edited.

**Callers / wiring to update:**
- `src/main.rs:195` - `run` calls `render`; unchanged, it inherits the progress line.
- `src/main.rs:226` and `src/main.rs:233` - the two unit tests call `render(200, 100, 16)`; unchanged, their assertions are unaffected.
- No other caller of `render` exists. Nothing else writes to standard error during a successful run.

**Config / schema / migrations:**
- None. No configuration file, schema, migration or new option.
- Retained records and their named consumer/owner: none. The progress line is emitted once, kept nowhere, and read by no code.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: `render` prints the rows done to standard error per row and terminates the line at the end.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No progress on standard output and no progress bytes in the image file. The image bytes for identical options are exactly what C1 produced.
- No timing, throttling, verbosity or quiet option, and no new command-line option of any kind.
- No change to pixels, sampling, the scene, the camera, `write_ppm`, `png::write_png`, option parsing or `Settings`.
- Do not test the exact progress text or its refresh cadence. No new test function is added for this phase.
- No new dependency, no `unsafe`, no thread for progress, and no second render loop or second output path.
- Do not swallow the image write result to make progress work. `run` and `main` keep their current error handling.
- Do not edit `AGENT-INSTRUCTIONS/LOCAL/gates.md`, `docs/requirements.md`, `README.md`, `Cargo.toml` or any file outside `src/main.rs`.
- No history, plan id or phase id in source comments.

**Tests:**
- New: none. Changed: none. Deleted: none. Budget: 0 new, 0 changed, 0 deleted. The progress text and cadence are explicitly not testable behaviour, and the existing three binary tests plus two unit tests already prove the image bytes, which must not change.
- Before any edit, capture the baseline the acceptance step compares against: run `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/c3-before.png` and record `sha256sum /tmp/opencode/c3-before.png`.
- Fast gate, run from the worktree (cargo is not on `PATH` here, so `~/.cargo/bin/cargo`): `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image, required because the render loop changes. After the edit, run the same 80 by 40 command to `/tmp/opencode/c3-after.png`, confirm its `sha256sum` equals the baseline, and open it with the image reader to confirm the sphere and sky gradient at 80 by 40. Agent generation: not affected, `AGENT-INSTRUCTIONS/SUBAGENTS/**` unchanged.
- Slow gate (>2 minutes): none. The 80 by 40 renders take well under a second each in release mode.

**User test (acceptance):**
- **Executor:** agent.
1. Run `~/.cargo/bin/cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/c3-progress.png 2>/tmp/opencode/c3-stderr.txt`. Expect exit status 0, no output on standard output, and `/tmp/opencode/c3-progress.png` written.
2. Read `/tmp/opencode/c3-stderr.txt`. Expect one overwritten progress line: carriage-return separated row counts ending at `40/40 rows`, followed by a terminating newline, so a later shell prompt would start on its own line.
3. Run `sha256sum /tmp/opencode/c3-progress.png /tmp/opencode/c3-before.png`. Expect identical hashes for the same options.
4. Open `/tmp/opencode/c3-progress.png` with the image reader. Expect the same 80 by 40 scene as the rendered-image gate.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] A render shows the rows done on standard error while it runs, on one overwritten line, terminated at the end.
- [ ] Standard output carries nothing and the image file carries no progress bytes.
- [ ] Image bytes for identical options are identical to the pre-change baseline (matching `sha256sum`).
- [ ] No new option, no pixel, sampling, scene, camera or format change.
- [ ] Named tests pass: the two unit tests in `src/main.rs` and the three in `tests/cli.rs`.
- [ ] Test budget respected: 0 test functions added, changed or deleted; the receipt reports those counts.
- [ ] Fast phase gate and the rendered-image conditional gate pass; no slow gate applies.
- [ ] `docs/requirements.md`, `README.md` and `AGENT-INSTRUCTIONS/LOCAL/gates.md` unchanged and still correct.
- [ ] Safety commit on branch `plan-c`.
- [ ] Revision-bound verification receipt exists; the agent-run acceptance steps have passing evidence.
- [ ] On passing evidence: compress this file into `phases/done/C3-progress-line.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.

**Exit:** a render shows its row share on standard error while it runs, the finished line is terminated, standard output is clean, and the image bytes are unchanged for identical options.
