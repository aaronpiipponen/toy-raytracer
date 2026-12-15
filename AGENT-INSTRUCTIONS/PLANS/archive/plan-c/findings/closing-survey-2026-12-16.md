# Closing survey — plan-c (output)

Date: 2026-12-16. Branch `plan-c`, HEAD `c36343eb04826ab091e87cc9ff79d3e69f28c171`.
Method: one independent read-only scout per area (PNG writer; command line and settings; render
loop and progress line; docs and tests), then one independent cross-check scout over all findings
claim by claim. This note is written by the orchestrator from those returns.

## Verdict

No defect within plan-c scope (requirements 11–13) needs remediation before release. The shipped
behaviour matches the requirements and the plan's design rules. Two minor items are recorded for
the release; one optional test hardening is noted. No remediation phase is proposed.

## Final gate run (recorded by the survey, at HEAD `c36343e`)

- `cargo build`, `cargo test` (5 unit + 3 CLI passed), `cargo clippy -- -D warnings`,
  `cargo fmt --check`, `git diff --check` — all pass.
- Rendered image: `cargo run --release -- --width 80 --height 40 --samples 4 --output
  /tmp/opencode/survey.png` exits 0, progress on stderr counts `1/40 rows` … `40/40 rows` with a
  terminating newline, and the PNG opens showing the sphere over the blue-to-white sky at 80×40.
  The same options with `--output /tmp/opencode/survey.ppm` write P3 text at 80×40.
  `--output /tmp/opencode/survey.jpg` exits 2 with error + usage on stderr and creates no file.

## Area findings (all cross-checked CONFIRMED unless noted)

### PNG writer (`src/png.rs`)

- Signature (`src/png.rs:47`), IHDR 8-bit RGB no interlace (`src/png.rs:26-29`), exactly one IDAT
  (`src/png.rs:49`), zlib header `0x78 0x01` (`src/png.rs:32`), stored blocks ≤65535 with LEN/NLEN
  and final flag (`src/png.rs:34-44`), Adler-32 trailer (`src/png.rs:45,80-89`), CRC-32 per chunk
  (`src/png.rs:54-62,65-78`), filter byte 0 per scanline (`src/png.rs:16-17`), shared `to_byte`.
  No dependency, no `unsafe`, no compression. Error propagation correct.
- Latent: an empty raw buffer would emit no final deflate block (`src/png.rs:34`). Unreachable —
  the CLI requires width/height ≥ 2 (`src/main.rs:174-182`) and the module is private with one
  caller. Not user-visible; no fix proposed.
- Coverage note (QUALIFIED): the test decoder (`tests/cli.rs:62-138`) handles multi-block streams
  but is only exercised at 8×4 (one stored block); the multi-block transition at the default
  400×200 is correct by inspection but untested. Optional hardening for the release
  (e.g. one decode at a size crossing 65,535 raw bytes); risk is regression-only.

### Command line and settings (`src/main.rs`)

- Defaults 400×200 / 16 samples / `render.png` (`src/main.rs:24-27,111-114`); the five options
  (`src/main.rs:124-158`); bad input → `error:` + usage on stderr, exit 2 (`src/main.rs:212-216`);
  explicit `--format` wins over the extension, otherwise `png`/`ppm` extension, else error
  (`src/main.rs:184-195`); settings resolved once before rendering; exactly one writer called
  (`src/main.rs:201-204`) with `write_ppm` retained (`src/main.rs:91-108`); unwritable path →
  exit 1, no fallback (`src/main.rs:218-221`); stdout carries nothing.
- Unspecified edges, not drift: no `--opt=value` form; case-sensitive `png`/`ppm` and extensions;
  repeated options last-wins; no upper bound on width/height/samples (extreme values overflow/OOM
  rather than a usage error — beyond hobby scope, noted only); an unwritable path is discovered
  only after the full render; `--output` consumes the next token literally (untested).
  Cross-check added: none of these contradicts requirement 12.

### Render loop and progress (`src/main.rs:64-83`)

- `--samples` validated ≥1 and averaged per pixel (`src/main.rs:135-144,64-77`) using the same
  unjittered ray — the plan's deliberate intermediate state (design rule 4); jitter and gamma
  remain the materials plan's, so requirement 5's final state is intentionally not yet met.
- Rows top-to-bottom (`src/main.rs:68-78`); progress `\r{done}/{height} rows` on stderr with flush
  (`src/main.rs:79-81`) and a terminating newline (`src/main.rs:83`); nothing on stdout; image
  bytes unchanged by C3 (identical sha256 before/after, recorded in C3's receipt).
- Deterministic, single-threaded, no `unsafe`; `Cargo.toml` has no dependency.
- Minor (QUALIFIED): the flush result is discarded (`src/main.rs:81`) with no comment saying the
  progress line is advisory. Trivial; an inference in the area report, not documented intent.
- Pre-existing `#[allow(dead_code)] mod rng` (`src/main.rs:7-9`) predates the plan and does not
  violate the plan's plumbing rule, since `--samples` genuinely reaches `render`.

### Documentation and tests

- `README.md:6` shows the real command; requirements 11–13 match the shipped behaviour; the two
  adapted unit tests (`src/main.rs:228-239`) and exactly three new CLI tests
  (`tests/cli.rs:158-258`) respect the budget and test public behaviour only (no exact
  usage-text assertion — a coverage weakness, since the rejection test asserts only non-empty
  stderr; the code does print the usage line at `src/main.rs:214`).
- `docs-pass.md` correctly records the shared `gates.md` fallback sentence for the release.
  **Wording drift (minor):** `docs-pass.md:8-9` says to delete the fallback "and keep the PNG
  command and the PPM command", but `gates.md:36-39` holds only the PNG command plus the fallback
  line — deleting it leaves no PPM command unless the release adds one. Fix at release: delete
  the fallback and add (or drop the mention of) a PPM gate command.

## User-review list

Nothing requiring a user decision. For acceptance only:

1. The two minor items above (multi-block decode coverage; `docs-pass.md` wording) are deferred
   to the release — the first optional, the second already a release item with corrected wording.
2. Unspecified CLI edges (no `--opt=value`, case sensitivity, no dimension upper bound) are
   accepted as-is; changing any of them would be new behaviour, not a fix.

## Bottom line

Accept the survey as-is: no remediation phase. Proceed to the release row once the survey is
accepted; the release clears `docs-pass.md` (with the wording fix above).
