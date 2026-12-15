## Phase C3 - Progress line

**Status:** active.
**Depends on:** C1 (done; `phases/done/C1-png-writer-and-command-line.md`) - consumes the
`render` loop and the resolved settings C1 leaves.
**Scope:** while rendering, report the share of rows done on standard error, overwriting one
line, and leave the finished line terminated. `src/main.rs` only. No pixel, sampling, scene,
camera or output-format change, and no new option.
**Gate level:** minimal - the only behavioural change is text on standard error during a
render; the image bytes for identical options are unchanged, which the acceptance steps prove
by byte comparison rather than by a new test.
**Simplicity statement:** no timing, throttling, verbosity or quiet option, no percentage
calculation, no progress callback or trait, and no change to the `render` signature. One
counter and one write per row, flushed so the overwritten line is visible before the next row
starts. The phase deletes nothing.

**Current state (verified):**
- `src/main.rs:60-78` - `fn render(width: usize, height: usize, samples: usize) ->
  Vec<Colour>`. The outer loop is `for row in (0..height).rev()`, so rows render from the top
  of the image down and `pixels` fills in that order. The inner loop pushes one averaged
  colour per column. Nothing writes to standard error today.
- `src/main.rs:187-195` - `fn run(settings: &Settings) -> io::Result<()>` is the only caller
  of `render`; it renders once, builds the image bytes in memory, and writes the output file.
- `src/main.rs:213-229` - the two existing unit tests call `render(200, 100, 16)`. They must
  keep passing unchanged; progress output on standard error does not affect their assertions.
- `src/main.rs:13-15` - imports already include `std::io::{self, Write}`, so `io::stderr()`
  and `flush()` need no new import.
- `tests/cli.rs` - the three C1 binary tests assert success, file contents and non-zero exits.
  None asserts that standard error is empty on a successful render, so the progress line
  breaks no assertion and no test file changes.
- `docs/requirements.md` item 13 already states the progress-line behaviour, so it stays true
  verbatim. `README.md` shows the run command and mentions no progress text, so it stays
  unchanged.
- HEAD is `899b592d68fc80c3dd0fc2bf7c692be14883a507` (C1). The render at baseline produces the
  bytes the finished phase must reproduce exactly.

**Read first (do not invent):**
- `src/main.rs` - `render` (lines 60-78), `run` (187-195) and the two unit tests (213-229).
  The row counter and the progress write go inside `render`, after the inner column loop.
- `docs/requirements.md` item 13 - "While rendering, a progress line on standard error shows
  the share of rows done." This phase implements exactly that sentence.
- `phases/done/C1-png-writer-and-command-line.md` - the frozen contract: `render` takes the
  sample count, standard output carries no image bytes, and one settings value drives a
  render. None of that changes here.

**Build plan:**

1. Baseline bytes (before any edit) - `~/.cargo/bin/cargo run --release -- --width 80
   --height 40 --samples 4 --output /tmp/opencode/c3-before.png` and the same command with
   `--output /tmp/opencode/c3-before.ppm`. Both must exit 0. These two files are the byte
   reference for acceptance step 3. Do not edit code before this step.
2. `src/main.rs`, `render` - add a row counter and one progress write per row:
   - Before the outer loop: `let mut rows_done = 0usize;`
   - After the inner column loop, still inside the outer loop:
     ```rust
     rows_done += 1;
     eprint!("\r{rows_done} / {height} rows");
     io::stderr().flush().expect("writing progress to standard error");
     ```
     The returned carriage return puts the text over the previous row's text on a terminal.
     The flush is what makes that overwrite visible before the next row renders; without it
     a line-buffered standard error holds the text until the final newline.
   - After the outer loop, before `pixels`: `eprintln!();` so the finished progress line ends
     with a newline and later output is not glued onto it.
   - Nothing else in `render` changes: same loop order, same per-pixel ray and averaging,
     same returned `Vec<Colour>`, same signature
     `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`.
3. `src/main.rs` doc comment on `render` (line 60) - extend the existing sentence to state
   that each finished row is reported as `<done> / <height> rows` on standard error. Keep it
   one short present-tense sentence; no other comment changes.
4. No other file changes. `tests/cli.rs`, `README.md`, `docs/requirements.md`, `Cargo.toml`
   and every other `src/` module stay untouched.

**Callers / wiring to update:**
- None. `render` keeps its signature and its only caller `run` (`src/main.rs:188`) is
  unchanged. The two unit tests that call `render` are unchanged. No import is added:
  `std::io::{self, Write}` at `src/main.rs:14` already covers `io::stderr()` and `flush()`.

**Config / schema / migrations:**
- None. No configuration file, no schema, no migration, no new option.
- Retained records and their named consumer/owner: none. The progress text is emitted to
  standard error and stored nowhere; its reader is the operator watching the terminal cycle
  decide whether the render is working or hung.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: row counter, one flushed progress write per finished row and a
  terminating newline in `render`, plus the `render` doc comment.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- No progress on standard output and no progress bytes in the image file. Standard error only.
- No change to pixels, sampling, scene, camera, formats or settings. Identical options give
  identical image bytes before and after this phase.
- No timing, throttling, verbosity, quiet or percentage option, and no second progress path
  beside the one in `render`.
- No new test function and no test of the exact progress text or its refresh cadence. The
  acceptance steps below are the proof, as the scoped phase states.
- No dependency, no `unsafe`, no thread and no new randomness. `Cargo.toml` stays untouched.
- No history, plan id or phase id in the code comment.
- Do not edit `AGENT-INSTRUCTIONS/LOCAL/gates.md`; its stale fallback sentence remains the
  release item recorded in `docs-pass.md`.

**Tests:**
- New: none. Changed: none. Deleted: none. Rationale: the scoped phase forbids testing the
  exact progress text or cadence, and byte-identity of the image is proven directly by the
  acceptance comparison, so a new test function would only restate the render or assert
  wording. The existing two unit tests and the three `tests/cli.rs` tests must pass
  unchanged.
- Budget: 0 new test functions, 0 changed, 0 deleted. The receipt states those counts.
- Fast gate: `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build`,
  `~/.cargo/bin/cargo clippy -- -D warnings`, `~/.cargo/bin/cargo fmt --check`,
  `git diff --check`.
- Conditional gates: rendered image, required because the render loop changes. Covered by the
  acceptance steps (a small render in PNG and PPM, opened and compared byte for byte with the
  baseline). Agent generation: not affected.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- Not a separate manual test: the steps below are run by the agent during the phase gate.
1. Baseline (build step 1, before the edit): render `--width 80 --height 40 --samples 4` to
   `/tmp/opencode/c3-before.png` and to `/tmp/opencode/c3-before.ppm`. Expect exit 0 and no
   progress text on standard error.
2. After the edit, run the same command with `--output /tmp/opencode/c3-after.png`,
   capturing standard error to a file and standard output separately. Expect exit 0, empty
   standard output, and a standard error file whose text is the 40 row reports ending in
   `40 / 40 rows` followed by a newline (carriage returns between reports).
3. Run `cmp /tmp/opencode/c3-before.png /tmp/opencode/c3-after.png`. Expect no output and
   exit 0: the image bytes are identical. Repeat with `--format ppm` (or a `.ppm` output) and
   `cmp` against `c3-before.ppm`; expect identical bytes.
4. Open `/tmp/opencode/c3-after.png` with the image reader. Expect the 80 by 40 scene: the
   sphere over the blue-to-white sky gradient, unchanged from before the phase.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (minimal) are satisfied.
- [ ] A render reports one carriage-return-prefixed `<done> / <height> rows` text per finished
      row on standard error, flushed before the next row, and the finished line ends with a
      newline.
- [ ] Standard output stays empty and no progress byte reaches the image file.
- [ ] PNG and PPM bytes for identical options are byte-identical to the pre-change baseline
      (`cmp` clean in acceptance step 3).
- [ ] `render` keeps its C1 signature; `run`, the settings and the scene are unchanged.
- [ ] Existing tests pass unchanged: the two unit tests in `src/main.rs` and the three in
      `tests/cli.rs`. Test budget respected: 0 added, 0 changed, 0 deleted; the receipt
      reports those counts.
- [ ] Fast gate passes (`cargo test`, `cargo build`, `cargo clippy -- -D warnings`,
      `cargo fmt --check`, `git diff --check`); no slow gate applies.
- [ ] `README.md` and `docs/requirements.md` are unchanged and remain accurate;
      `AGENT-INSTRUCTIONS/LOCAL/gates.md` is unchanged.
- [ ] Safety commit on branch `plan-c`.
- [ ] Revision-bound verification receipt exists; the agent-run acceptance steps have passing
      evidence.
- [ ] On passing evidence: compress this file into `done/C3-progress-line.md` (frozen contract
      only) and flip the `full-plan.md` status row to `done`.

**Exit:** a render shows the count of finished rows over the total on standard error while it
runs, the finished line is newline-terminated, standard output stays clean, and the written
image is byte-identical to the same render before this phase.
