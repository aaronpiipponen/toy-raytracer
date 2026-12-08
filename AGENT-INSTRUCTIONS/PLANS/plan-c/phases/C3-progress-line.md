## Phase C3 - Progress line

**Status:** active.
**Depends on:** C1, its `render(width, height, samples)` signature and the resolved settings
(`phases/done/C1-png-writer-and-command-line.md`).
**Scope:** report the share of rows done on standard error while `render` runs, as one line that each
finished row overwrites and that is terminated when the render ends. The phase adds one sentence to
`render`'s doc comment and brings the four carry-over doc comments named in steps 5 to 8 into the
style guide's form. Nothing else changes.
**Gate level:** standard. The phase changes runtime output a user watches, so it cannot be `minimal`;
it adds no durable state, contract or trust boundary, so it is not `full`. The rendered-image
conditional gate covers the touched render loop.
**Simplicity statement:** no timer, throttle, redraw interval, verbosity option, environment
variable or configuration key. Every finished row writes an update and the loop performs no other
new work. The program has no user interface beyond its command line, so the progress line has no
reference element and carries no styling.

**Current state (verified):**
- `src/main.rs:60-78` - `fn render(width: usize, height: usize, samples: usize) -> Vec<Colour>`. The
  outer loop is `for row in (0..height).rev()` at line 65, so rows run from the top. The inner column
  loop pushes one pixel per column, and line 74 pushes the averaged colour once all `samples` rays of
  that pixel are added.
- `src/main.rs:190-198` - `fn run(settings: &Settings) -> io::Result<()>` calls `render` once and
  writes one file. It prints nothing on success.
- `src/main.rs:200-215` - `fn main()` prints only error messages, each on standard error. A
  successful run writes nothing to standard output.
- `src/main.rs:221-232` - `the_center_pixel_shows_the_sphere_facing_the_camera` and
  `the_top_row_is_sky` call `render(200, 100, 16)` and read the returned pixels.
- `tests/cli.rs:23-74` - `writes_a_png_whose_pixels_match_the_ppm_render` captures the binary's
  `Output` for both runs and checks exit status and pixels. It asserts nothing about standard output
  or standard error.
- `tests/cli.rs:76-157` - the other two tests check rejected input and format selection. They assert
  that standard error is non-empty only for rejected input.
- `docs/requirements.md:41` - item 13 asks for a progress line on standard error showing the share of
  rows done.
- The reference PPM file `/tmp/opencode/c3-before.ppm` comes from revision `398b7a3` and represents
  `--width 16 --height 8 --samples 2 --output` at that revision. Its SHA-256 is
  `a71cecd23226f045a2de92238d4c1d872dc34a8316103526655eafca5d4b56c5`.

**Read first (do not invent):**
- `src/main.rs` - the whole file: `render`, `run`, `main`, `to_byte`, the doc comments and the two
  unit tests.
- `tests/cli.rs` - confirms `writes_a_png_whose_pixels_match_the_ppm_render` already holds both runs'
  `Output` values and asserts nothing about their streams.
- `src/png.rs:39`, `src/png.rs:80` and `src/png.rs:93` - the three function doc comments the
  carry-over rewrites.
- `docs/requirements.md` item 13 - the only statement of the progress-line behaviour.
- `phases/done/C1-png-writer-and-command-line.md` - the output contract this phase must not disturb.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - the doc comment form for the
  carry-over edits.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and rendered-image gate commands. Read only.

**Build plan:**
1. `src/main.rs`, `render` - keep the signature. Close each outer-loop iteration, after the inner
   column loop, with this update:
   ```rust
   let done = height - row;
   let percent = done * 100 / height;
   eprint!("\r{percent}%");
   ```
   `row` counts down from `height - 1`, so `done` is the number of finished rows, `1` at the first
   row and `height` at the last. The last update is `100%`. `parse_args` rejects a height below 2, so
   the division is safe. `eprint!` writes to standard error, which Rust leaves unbuffered, so each
   update appears without an explicit flush. `percent` never decreases, so a shorter update never
   leaves characters from a longer one behind.
2. `src/main.rs`, `render` - after the outer loop closes and before `pixels` is returned, write
   `eprintln!();` so the progress line ends with a newline and later terminal output starts on its
   own line.
3. `src/main.rs`, `render` doc comment - add one present-tense sentence stating the side effect:
   "Reports the share of rows done on standard error as each row finishes." Keep the existing
   sentence.
4. `tests/cli.rs`, `writes_a_png_whose_pixels_match_the_ppm_render` - after the existing success
   assertion on `png_run`, add four assertions on the captured streams, with no assertion on the
   progress wording or its cadence:
   ```rust
   assert!(png_run.stdout.is_empty(), "standard output carries no image bytes");
   assert!(!png_run.stderr.is_empty(), "the progress line reaches standard error");
   assert!(png_run.stderr.contains(&b'\r'), "each row overwrites the one line");
   assert!(png_run.stderr.ends_with(b"\n"), "the progress line is terminated");
   ```
   The test function count does not change: this adapts an existing test instead of adding one.
5. `src/png.rs:39`, `scanline_data` doc comment - replace the noun-phrase opening with an imperative
   sentence: `/// Build the filtered scanlines: a filter byte of 0 then three colour bytes per pixel,
   row by row.` Keep the rest of the sentence.
6. `src/png.rs:80`, `crc32` doc comment - replace the noun-phrase opening with
   `/// Return the standard reflected CRC-32 of the type bytes followed by the data.`
7. `src/png.rs:93`, `adler32` doc comment - replace the noun-phrase opening with
   `/// Return the Adler-32 checksum of `data` with modulus 65521.`
8. `src/main.rs:165`, `to_byte` - add one doc comment above it, since the function has none:
   `/// Scale a channel in the range 0 to 1 to an 8-bit value, clamping values outside that range.`
9. No further edit. `run`, `main`, `parse_args`, `write_png`, `write_ppm` bodies, the other doc
   comments and the other tests stay as they are.

**Callers / wiring to update:**
- None. `render` keeps its signature, and its only product caller is `run` at `src/main.rs:191`.
  The two unit tests call it with the same three arguments. No import changes: `eprint!` and
  `eprintln!` are macros from the standard prelude, and `io` is already imported.

**Config / schema / migrations:**
- None. No configuration key, schema or migration.
- Retained records and their named consumer/owner: none. The progress line is transient terminal
  output and is not stored anywhere.

**Touched files:**
<!-- touched-files:start -->
- `src/main.rs` - changed: one progress update per finished row, a terminating newline, one doc
  comment sentence in `render`, and a doc comment on `to_byte`.
- `src/png.rs` - changed: three function doc comments open with an imperative sentence.
- `tests/cli.rs` - changed: `writes_a_png_whose_pixels_match_the_ppm_render` asserts the progress
  line on standard error and an empty standard output.
- Adds: nothing.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Write the progress line only to standard error. No `print!` or `println!`, no progress byte in the
  image file, and nothing on standard output.
- Update one line with `\r` per finished row, not one new line per row, and terminate the line once
  when the render ends.
- No timer, throttle, redraw interval, verbosity flag, environment variable or configuration key.
- Do not change pixel math, sampling, the scene, the camera, the `render` signature, the PNG or PPM
  writers, option parsing, exit codes or error output.
- Do not add or delete a test function. The phase adapts one existing test only (REPO-RULES §3a).
- Do not assert progress wording or cadence anywhere. The only stream assertions are the four named
  in step 4.
- Do not edit `README.md`, `docs/requirements.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md` or any
  `AGENT-INSTRUCTIONS/` file outside `AGENT-INSTRUCTIONS/PLANS/plan-c/`. Requirement 13 already
  describes the line.
- Do not leave progress content in a repository file. It goes to standard error only.

**Tests:**
- New/changed/deleted: `tests/cli.rs` - `writes_a_png_whose_pixels_match_the_ppm_render`: gains the
  four stream assertions in step 4. No test function is added or deleted, so the phase adds zero and
  changes one. The §3a reason for zero new functions is that the existing binary test already captures
  the run that produces the progress line, so one adapted test proves the behaviour without a second
  process run. The fast gate runs the whole suite: five unit tests and three CLI tests.
- Fast gate, run from the worktree with `~/.cargo/bin/cargo`:
  `~/.cargo/bin/cargo build`, `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo clippy -- -D warnings`,
  `~/.cargo/bin/cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image, required because the render loop changes. Build the release
  binary once with `~/.cargo/bin/cargo build --release`, then run the binary directly so cargo's own
  standard-error lines stay out of the capture:
  ```sh
  target/release/toy-raytracer --width 16 --height 8 --samples 2 --output /tmp/opencode/c3-after.ppm 2>/tmp/opencode/c3.progress >/tmp/opencode/c3.stdout
  ```
  Then:
  - `cmp /tmp/opencode/c3-before.ppm /tmp/opencode/c3-after.ppm` prints nothing.
  - `wc -c < /tmp/opencode/c3.stdout` prints `0`.
  - `wc -l < /tmp/opencode/c3.progress` prints `1`.
  - `tr -cd '\r' < /tmp/opencode/c3.progress | wc -c` prints `8`, one update per finished row.
  - `tail -c 5 /tmp/opencode/c3.progress` prints `100%` and the closing newline.
  - Render `target/release/toy-raytracer --width 80 --height 40 --samples 4 --output
    /tmp/opencode/render.png` and open that PNG with the `read` tool, which renders images, to confirm
    the sphere over the sky gradient at 80 by 40.
  If `/tmp/opencode/c3-before.ppm` is missing, before editing any file run
  `~/.cargo/bin/cargo build --release` and then
  `target/release/toy-raytracer --width 16 --height 8 --samples 2 --output /tmp/opencode/c3-before.ppm`
  at the untouched head and confirm `sha256sum /tmp/opencode/c3-before.ppm` prints
  `a71cecd23226f045a2de92238d4c1d872dc34a8316103526655eafca5d4b56c5`.
  Agent generation: not affected.
- Slow gate (>2 minutes): none. The default 400 by 200 at 16 samples renders in well under a second
  in release mode.

**Acceptance test:**
- **Executor:** agent.
1. Run `target/release/toy-raytracer --width 16 --height 8 --samples 2 --output
   /tmp/opencode/c3-accept.ppm 2>/tmp/opencode/c3-accept.progress
   >/tmp/opencode/c3-accept.stdout` after `~/.cargo/bin/cargo build --release`. Expect exit status 0.
2. Expect `cmp /tmp/opencode/c3-before.ppm /tmp/opencode/c3-accept.ppm` to print nothing and
   `wc -c < /tmp/opencode/c3-accept.stdout` to print `0`.
3. Expect `wc -l < /tmp/opencode/c3-accept.progress` to print `1`, `tr -cd '\r' <
   /tmp/opencode/c3-accept.progress | wc -c` to print `8`, and `tail -c 5
   /tmp/opencode/c3-accept.progress` to print `100%` and a newline.
4. Run `target/release/toy-raytracer --width 80 --height 40 --samples 4 --output
   /tmp/opencode/c3-accept.png`. Open the PNG with the `read` tool and confirm the 80 by 40 sphere
   over the blue-to-white sky gradient.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (standard) are satisfied.
- [ ] A render writes one standard-error line that each finished row overwrites, ending at `100%`
      and terminated with a newline.
- [ ] Standard output stays empty and the image bytes match revision `398b7a3` for the same options.
- [ ] Named tests pass. Test budget: 0 added, 1 changed, 0 deleted.
- [ ] The three `src/png.rs` doc comments and the `to_byte` doc comment read in imperative form and
      follow `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md`, and `render`'s doc comment
      states the progress side effect.
- [ ] Fast phase gate and the rendered-image conditional gate from
      `AGENT-INSTRUCTIONS/BUILDING/VERIFICATION-COMMITS-DEPLOY.md` §1 pass; no slow gate applies.
- [ ] `docs/requirements.md` item 13 describes the behaviour and carries no edit; `README.md` and
      `AGENT-INSTRUCTIONS/LOCAL/gates.md` carry no edit.
- [ ] No new option, configuration key, record, dependency, `unsafe` or thread, and the same options
      still produce the same bytes.
- [ ] Safety commit on branch `plan-c`.
- [ ] Revision-bound verification receipt exists; the agent-run `Acceptance test` steps have passing
      evidence.
- [ ] On passing evidence: compress this file into `phases/done/C3-progress-line.md` (frozen contract
      only) and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote `Z1` and detail it.

**Exit:** while rendering, the program updates one standard-error line with the share of rows done,
finishes it at `100%`, and leaves the image bytes and standard output as they were. `render`'s doc
comment states that side effect, and the three `src/png.rs` doc comments and the `to_byte` doc
comment open in the style guide's form.
