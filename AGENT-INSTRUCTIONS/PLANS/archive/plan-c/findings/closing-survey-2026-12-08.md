# Closing survey - output plan

**Date:** 2026-12-08
**Surveyed commit:** `8e38d28b558da9a29e48299af8f6b9f0c46d61e6` on branch `plan-c`
**Scope:** the files the output plan added or changed: the PNG writer, the command line and
settings, the render loop and progress line, and the documentation the plan touches. Read-only;
no finding is fixed here.

## Summary

No behavioural finding. The PNG writer, the command line, the render loop and the permanent docs
match requirements 11 to 13 and the C1 and C3 frozen contracts, except C1's pre-C3 `render`
signature, which C3's callback form supersedes. The remaining items are minor test coverage
observations and one corrected plan-record line; none blocks the plan.

## Area A - PNG writer

**No finding.** Checked the signature, the `IHDR` fields (8-bit, colour type 2, no interlace), one
`IDAT` of zlib stored deflate blocks, the per-scanline filter byte, the per-chunk CRC-32, the
Adler-32 trailer, and the absence of a dependency or `unsafe`.

- Signature bytes `89 50 4E 47 0D 0A 1A 0A` at `src/png.rs:9`.
- `IHDR` five trailing bytes `[8, 2, 0, 0, 0]` at `src/png.rs:27-31`.
- One `IDAT` then `IEND` at `src/png.rs:33-34`; filter byte `0` per row at `src/png.rs:42`.
- CRC-32 over type and data at `src/png.rs:85,90-102`; Adler-32 trailer at `src/png.rs:76,105-114`.
- `Cargo.toml` `[dependencies]` is empty; no `unsafe` in `src/` or `tests/`.

Out-of-scope observations, not investigated:
- `src/png.rs:82` casts the chunk length to `u32` without a guard; irrelevant at this project's
  image sizes.
- The test decoder in `tests/cli.rs:220-252` supports exactly this writer's stored-block layout; it
  is a conformance helper for the test, not product code.

## Area B - Command line and settings

**No behavioural finding.** Checked the five options, the defaults, explicit-format precedence, the
rejections, the exits, the absence of an output file on a bad argument, and clean standard output.

- Defaults 400, 200, 16 and `render.png` at `src/main.rs:23-26`, applied at `src/main.rs:128-131`.
- Five options parsed at `src/main.rs:135-174`; unknown arguments rejected at `src/main.rs:172`.
- Width/height at least 2 at `src/main.rs:140-149` and samples at least 1 at `src/main.rs:152-157`;
  `--format` limited to `png`/`ppm` at `src/main.rs:163-170`.
- Explicit format first, else the extension, else an error at `src/main.rs:187-196`.
- Argument errors exit 2 and render/write errors exit 1 at `src/main.rs:219-233`; the image is
  encoded in memory before the single `fs::write` at `src/main.rs:200-217`, so a rejected argument
  creates no file.

Minor coverage observations:
- minor - the CLI tests assert a non-zero exit but not the frozen status 2 for argument errors and
  1 for run errors; a swap would pass. `tests/cli.rs:104` against the C1 contract.
- minor - no test exercises an unknown `--format` value, though `src/main.rs:168` handles it.
- minor - no test asserts the no-argument defaults 400 by 200, 16 samples, `render.png`
  (`src/main.rs:23-26,128-131`). The agent-run acceptance step did exercise the no-argument run.
- minor - an out-of-range `--width`/`--height` is untested (`src/main.rs:140-149`); only
  `--samples 0` is covered.

## Area C - Render loop and progress line

**No finding.** Checked that progress goes only to standard error through the `run` callback, that
the line is rewritten in place and terminated, that both formats report it, that standard output is
empty, that images are byte-identical, and that the build is single-threaded, dependency-free and
free of `unsafe`.

- `render` writes nothing and calls `progress(height - row)` after each row at `src/main.rs:63-84`;
  `run` is the only production caller at `src/main.rs:200-202`, rewriting with `\r` and terminating
  with one `eprintln!()` at `src/main.rs:202,210`.
- Progress is emitted before the format branch at `src/main.rs:204-214`, so both formats report it.
- No `print!`/`println!` exists; the only standard-stream writes are `eprint!`/`eprintln!`, and the
  image writers write to their own output sinks (`src/main.rs:99,101`; `src/png.rs:25,82-85`). The
  progress test asserts empty standard output at `tests/cli.rs:70`.
- The pixel path consumes no randomness, takes no time or environment input, and the writers are
  deterministic; only `std::env::args()` feeds the settings (`src/main.rs:220`).
- Single-threaded, no `unsafe`, empty `[dependencies]`, and `render` is the only pixel producer.

Out-of-scope observations, not investigated:
- No automated test compares two runs' image bytes for equality; the C3 acceptance used `cmp`
  manually and they matched.
- The progress test covers the PNG format only; PPM progress is correct by construction.
- `src/rng.rs` is compiled with `#[allow(dead_code)]` as a placeholder for later plans
  (`src/main.rs:7-9`).

## Area D - Documentation this plan touches

**No permanent-doc finding.** Checked `README.md`, `docs/requirements.md` items 11 to 13,
`docs-pass.md` and the rendered-image gate in `gates.md`.

- `README.md:6` shows `cargo run --release -- --output image.png`, which `parse_args` accepts.
- `docs/requirements.md:34-41` matches the writer, the options and the progress line.
- `gates.md:35-39` carries the real PNG gate command; line 39 is exactly the fallback sentence
  recorded in `docs-pass.md:6-7`.
- No plan id or history appears in `README.md` or `docs/requirements.md`.

Plan-record item (corrected during write-up):
- minor - `docs-pass.md` told the release to "keep the PNG command and the PPM command", but the
  only PPM line in `gates.md` is inside the fallback sentence being deleted. The deferral now says
  to delete that sentence, keep the PNG command, and rely on `--format ppm` or a `.ppm` path for
  PPM; no separate PPM gate line exists. `docs-pass.md:6-9` against `gates.md:35-39`.

Out-of-scope observations, not investigated:
- `src/rng.rs` and the comment referring to "the plans" predate this plan (`src/main.rs:7-9`).
- Requirements 1 to 10 (materials, jitter and gamma, shapes) are other plans' work, not this plan's.

## Cross-check

One independent read-only `ops-scout` checked every claim in the draft note against the code and
docs, claim by claim. All substantive findings and their evidence were supported. Three defects in
the note's own citations and wording were found and fixed here; none changes a finding:

- the samples check in Area B now cites `src/main.rs:152-157`, outside the width/height range;
- Area C now says only that no `print!`/`println!` exists, and names the writers' own output sinks;
- Area C now scopes "no time or environment input" to the pixel path, since `std::env::args()`
  feeds the settings.

The cross-check added no finding of its own and surveyed no fifth area. Overall: the note's
substantive findings and evidence are accurate.

## Acceptance render

Run at the surveyed commit `8e38d28` from the `plan-c` worktree:

- `cargo run --release -- --width 80 --height 40 --samples 4 --output /tmp/opencode/acceptance.png`
  - exit 0, standard output 0 bytes, one `\r`-rewritten percentage line on standard error ending
    with `\n`, file 9708 bytes, opened as an 80 by 40 8-bit RGB non-interlaced PNG showing the
    sphere over the sky-and-ground scene.
- `cargo run --release -- --output /tmp/opencode/acceptance-full.png`
  - exit 0, standard output 0 bytes, one terminated progress line on standard error, file 240283
    bytes, opened as a 400 by 200 8-bit RGB non-interlaced PNG showing the same scene.

## User acceptance

Accepted by the user on 2026-12-08 after reading this note and inspecting
`/tmp/opencode/acceptance.png` and `/tmp/opencode/acceptance-full.png`. No finding was rejected and
no fix was requested.

## Environment note

The seed's user-test command list parsed the pre-plan PPM-on-stdout image, which this plan
deliberately removed; it was updated to file-based PNG and PPM commands so the user test can check
the product. Recorded in `autonomous-decisions.md`.
