# Closing survey - plan-c (output)

- **Date:** 2026-12-09.
- **Branch:** `plan-c`, head `33f51c8`, range `e180476..33f51c8`.
- **Scope surveyed:** the PNG writer, the command line and resolved settings, the render loop and
  the progress line, and the docs, tests and plan state this plan produced.

## Method

Four independent read-only `ops-scout` area reports (PNG writer; command line and settings; render
loop and progress line; docs, tests and plan conformance), then one independent read-only
cross-check scout that verified all 30 claims one by one against the files. The orchestrator ran the
fast gate and the rendered-image check itself and wrote this note.

## Verification evidence

- Fast gate at `33f51c8`, worktree clean: `cargo build`; `cargo test` (5 unit + 3 integration, all
  pass); `cargo clippy -- -D warnings`; `cargo fmt --check`; `git diff --check`.
- Rendered-image gate: `./target/release/toy-raytracer --width 80 --height 40 --samples 4 --output
  /tmp/opencode/survey-render.png` exits 0, writes 0 bytes to standard output, and prints 40
  carriage-return updates `1/40` through `40/40` plus a final newline on standard error. `file`
  reports "PNG image data, 80 x 40, 8-bit/color RGB, non-interlaced"; the image was opened and shows
  the sphere with its normal colouring over the sky and ground gradient.
- Defaults: an empty-cwd default run writes a valid 400 by 200 `render.png` and nothing on stdout.
- PPM: `.ppm` output and `--format ppm` still write P3 text reachable through `write_ppm`.
- Reproducibility: repeated runs with the same options produce byte-identical files.

## Result

Requirements 11, 12, 13 and 14 are met. Requirement 11's PNG is one IDAT of stored deflate blocks
with correct per-chunk CRC-32 and Adler-32; requirement 12's five options, defaults, extension
format, explicit-`--format` precedence, last-value-wins and usage-plus-non-zero error rule all hold;
requirement 13's one-line stderr progress works; requirement 14's gates pass. Items 5's jitter and
gamma and item 6's seeded randomness remain the materials plan's work and are not claimed here.
The only stale document is `AGENT-INSTRUCTIONS/LOCAL/gates.md`'s fallback sentence, correctly left
for the release and recorded in `docs-pass.md`.

## Findings and disposition

Corrected in this survey: the `docs-pass.md` release instruction said to "keep the PNG command and
the PPM command", but `gates.md` has no separate PPM command; the note now says to delete the stale
fallback sentence and gives the `--format ppm` form the release may add if it wants PPM coverage.

Known limitations, left unchanged (no requirement is broken, each is an uncommon input):

- **Unbounded numeric options.** `--width`, `--height` and `--samples` have lower bounds only. An
  absurd size aborts with an allocation failure (non-zero exit, no image) instead of a usage line;
  the size arithmetic in `src/main.rs` and the `as u32` casts in `src/png.rs` share this missing
  upper bound. Adding a maximum would be a policy value the requirements do not state.
- **Non-UTF-8 arguments panic.** `std::env::args()` panics (exit 101) for an argument that is not
  valid UTF-8, so the error is not the usage line. Requirements name no such input; the program
  still fails loudly and writes no image.
- **`--output -` is an ordinary filename.** With no `--format` it is rejected for having no
  extension; with `--format` it writes a file named `-`. Standard-output images are a stated
  carry-over, not a feature, and `-` is not special-cased.
- **Minimum image size is 2 by 2.** The renderer maps pixel centres with `width - 1` and
  `height - 1`, so 1-pixel dimensions are rejected with a clear message; the requirement states no
  minimum and a 1-pixel render is not a product use.

Test-strength notes, no change (the phase test budget is full at 3 added):

- `tests/cli.rs`'s PNG checksums copy `src/png.rs`'s algorithm; an independent decoder (Python
  zlib/`file`) plus the opened image are what validate the writer.
- The reject test asserts non-zero exit and non-empty stderr, so a regression to a panic would also
  pass it; exact usage wording is deliberately not asserted.
- The two `src/main.rs` unit tests exercise the `render` seam; the workspace rules explicitly allow
  rendering tests that check a few pixels.
- `--samples` changes cost only, not bytes, because rays are identical until the materials plan adds
  jitter; this is the plan's stated intermediate state. Byte output is identical across sample
  counts (per-channel f64 differences never change a byte).

## User review

Nothing needs a user decision to keep the result correct. The four known limitations above are the
only items a owner might choose to tighten later; none is planned or diagnosed as a defect.
