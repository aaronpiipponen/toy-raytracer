# Output Plan

> **Status:** implemented, surveyed and released 2026-12-09 on branch `plan-c`; archived.
> **Scope:** how the program is run and what it writes: the PNG writer, the command line and the
> progress line (`docs/requirements.md` items 11 to 13).
> **Out of scope:** materials, sampling, jitter and scattering (the materials plan); shapes, hit
> data and bounding boxes (the geometry plan).
> **Target:** a correct, small hobby raytracer. Every phase here is product work; no phase is an
> experiment.
>
> **How to use this plan:** expand exactly one phase into an implementation-grade phase from
> current code before coding. Discuss and edit phase boundaries here first. The cleanup rows are never detailed.

## Phase status

| Phase | Title | Status | Gate level | Depends on | Phase file | Exit state | Move-on gate |
|---|---|---|---|---|---|---|---|
| C1 | PNG writer and command line | done | standard | - | `phases/done/C1-png-writer-and-command-line.md` | the program writes a real PNG at the chosen size, path and format from the command line | fast gate green, the written PNG opens, PPM still writes |
| C2 | (merged into C1) | not applicable | - | - | - | - | - |
| C3 | Progress line | done | standard | C1 | `phases/done/C3-progress-line.md` | rendering shows the share of rows done on standard error | fast gate green, progress observed, image unchanged |
| SV | Closing survey | done | - | - | `findings/2026-12-09-closing-survey.md` | the survey note is accepted, or its remediation is done | the user accepts the survey results and its remediation is done |
| REL | Release | done | - | - | - | the release is complete and the plan is archived | the user runs `/release` and it completes |

C2 was folded into C1 so that PPM never becomes unreachable code and the format choice exists in
the same change that makes `render.png` the default.

## How to implement this plan

1. Read `docs/requirements.md` items 11 to 13, the README, `AGENT-INSTRUCTIONS/LOCAL/gates.md` and
   the code the selected phase touches before detailing it.
2. Never invent a name, signature, path or option. If something the phase names does not exist,
   stop and report drift.
3. One phase at a time. Commits whenever useful, no squashing, never on `main`.
4. Product code: no dependency, no hardcoded second path, no `allow(dead_code)` to paper over
   plumbing. `Cargo.toml` stays dependency-free.
5. Run the fast gate in `AGENT-INSTRUCTIONS/LOCAL/gates.md`, plus the rendered-image conditional
   gate whenever the render loop or the output format changes.
6. Fail loudly: a bad option, a bad value or an unwritable output path reports and exits non-zero;
   no silent fallback format or path.
7. Update the README in the phase that makes its usage line wrong. A genuine deferral to the release
   goes in `docs-pass.md`.

## Binding design rules

1. No dependency. The PNG is built from stored (uncompressed) deflate blocks, with CRC-32 per chunk
   and Adler-32 in the zlib trailer computed in the writer itself. No crate, no build script, no
   bundled compressor.
2. The PNG writer lives in `src/png.rs`. The PPM writer stays `write_ppm` in `src/main.rs`. `main`
   resolves the options and calls exactly one of them; there is no third output path.
3. Options resolve once into one set of settings before rendering. Defaults are 400 by 200, 16
   samples, `render.png`, and the format from the output file's extension. An explicit `--format`
   wins over the extension. An unknown option, a value that does not parse, an unrecognised format
   or an unrecognised output extension prints a usage line and exits non-zero.
4. `--samples` is accepted and validated here and passed into the render loop as a parameter; each
   pixel averages that many rays. The rays are not jittered yet, because scattering belongs to the
   materials plan, so today every sample count produces the same bytes at `samples` times the cost.
   That is the honest intermediate state: this plan must not add jitter or scattering, and the
   materials plan fills it in. The render signature is the seam the materials plan consumes.
5. Standard output stays clean: the image goes only to the output file and the progress line only to
   standard error. No image bytes on stdout.
6. Rendering stays reproducible: the same options give the same bytes. No new randomness, no time,
   no environment-dependent output.
7. Single-threaded, no `unsafe`, one concept per module, shared types in the module that defines the
   concept. Every module starts with a `//!` line.
8. Docs follow the change: the README run example is updated by the phase that makes it wrong. The
   rendered-image fallback sentence in `AGENT-INSTRUCTIONS/LOCAL/gates.md` stays until the release,
   because that file is shared by every worktree and the sentence is still true where this plan's
   command line has not landed; its removal is recorded in `docs-pass.md`.

## Starting state

- `src/main.rs` renders a fixed 200 by 100 through `render(width, height)` and writes ASCII PPM
  (P3, maximum 255) to standard output through `write_ppm(out, width, height, pixels)`; `to_byte`
  clamps and scales a channel. There is no option parsing and `std::env::args` is unused.
- Two tests in `src/main.rs` pin the centre pixel and the top row from `render(200, 100)`.
- `README.md` shows `cargo run > image.ppm`. `AGENT-INSTRUCTIONS/LOCAL/gates.md` carries the same
  fallback ("until the command-line phase lands, `cargo run --release > render.ppm`").
- There is no `src/png.rs` and `Cargo.toml` has no dependency.
- Known gaps: no PNG writer, no command line, no progress line, and the rendered size is 200 by 100
  rather than the required 400 by 200.

What later phases inherit:

- `render` gains the sample count; `write_ppm` stays reachable through `--format ppm`.
- The output file is the only place the image goes; stdout carries nothing but what the user asks
  for.
- One resolved settings value per render; later phases add behaviour behind it, not a second parse.

## Scoped phases

### C1 - PNG writer and command line

Done; frozen contract in `phases/done/C1-png-writer-and-command-line.md`. `src/png.rs` writes a
dependency-free 8-bit RGB PNG from stored deflate blocks with per-chunk CRC-32 and an Adler-32
trailer. One hand-parsed command line resolves `--width`, `--height`, `--samples`, `--output` and
`--format` into a single `Settings`, and `main` renders once and writes exactly one format to the
file. PPM stays reachable through `--format ppm`, and the README run example uses the real command
line. The stale `gates.md` fallback sentence stays a release item in `docs-pass.md`.

### C3 - Progress line

Done; frozen contract in `phases/done/C3-progress-line.md`. `render` takes a progress writer and a
sample count, reports the finished-row share on standard error as one overwritten line ending in a
newline, and returns a fallible result. Standard output stays empty and the image bytes are
unchanged for the same options.

## Cleanup

The plan ends with the cleanup stage: `SV` surveys the PNG writer, the command line and settings, the render loop and progress line, and the docs this plan changed; `REL` releases and archives the plan. The survey compares the result with requirements 11 to 13 and includes the rendered image. These rows are never detailed; the `cleanup` skill holds the instructions.

## Carry-overs

- Writing the image to standard output (`--output -`) is not required and is not planned.
- The PNG is deliberately uncompressed stored blocks, as requirement 11 states; no size or speed
  optimisation is planned.
- Jittered sampling and gamma correction are the materials plan's, not this plan's.
- Deferred to the release: deleting the now-unnecessary rendered-image fallback sentence in
  `AGENT-INSTRUCTIONS/LOCAL/gates.md` (see `docs-pass.md`). The README is updated in C1.
