# Survey - command line and settings (2026-12-09)

Read-only `ops-scout` area return for plan-c's closing survey.

## Verdict

Correct against `docs/requirements.md` item 12 and the plan's binding rules. The three added tests
are public-behaviour, through-the-binary and not over-tight. No fix required.

## Evidence

- `src/main.rs:23-26` - defaults 400/200/16/`render.png`; `src/main.rs:28` one usage line.
- `src/main.rs:36-42` - `Settings`; `src/main.rs:116-147` `parse_args` returns it;
  `src/main.rs:193-207` `run` takes `&Settings`.
- `src/main.rs:127-133` - `--width`/`--height` min 2, `--samples` min 1; `src/main.rs:159-167`
  `parse_dimension`.
- Last repeated value wins: assignments at `src/main.rs:127-135`; verified
  `--width 20 --height 6 --width 8` produced `P3 8 6`.
- Explicit format wins: `src/main.rs:139`, `:179-191`; verified `--format ppm --output forced.png`
  wrote PPM `P3`.
- Extension selection: `src/main.rs:183-190`; `.png` -> PNG, `.ppm` -> `P3`.
- Loud failures: `src/main.rs:136` unknown arg, `:162` unparsable, `:174` unknown format,
  `:186-189` unknown extension; parse errors exit 2 (`:211-223`), run errors exit 1.
- Unwritable output: `src/main.rs:206` `fs::write`; `/nonexistent-dir/x.png` gives
  `error: No such file or directory (os error 2)`, exit 1, no file.
- stdout clean, progress on stderr: `src/main.rs:194`, `:84-87`; every success run had
  `stdout_bytes=0`.
- No `--help`/`--quiet`/extra option: match arms are exactly the five at `src/main.rs:126-136`;
  `--help` and `--quiet` both exit 2 with `error: unknown argument`.
- Tests: exactly three added at `tests/cli.rs:40,88,109`; the two `src/main.rs` tests (`230,237`)
  are adaptations. `tests/cli.rs:11-15` uses `CARGO_BIN_EXE_toy-raytracer`. Rejection test asserts
  only `!stderr.is_empty()` (`tests/cli.rs:101-104`), not exact wording.

## Findings (informational / low, none a defect)

- Low: `tests/cli.rs:101-104` checks only that stderr is non-empty for bad input; requirement 12 says
  a usage line is printed. A `"usage"` substring check would pin it without exact wording, but the
  binary does print `USAGE` (`src/main.rs:218-221`).
- Info: defaults, empty stdout and last-value-wins are correct but not test-pinned.
- Info: an unwritable output path is detected only at `fs::write` after the full render
  (`src/main.rs:195-206`); it fails loudly and exits 1.
- Info: `--format png --output x.jpg` writes PNG bytes into a `.jpg` because explicit format wins;
  correct per plan.
