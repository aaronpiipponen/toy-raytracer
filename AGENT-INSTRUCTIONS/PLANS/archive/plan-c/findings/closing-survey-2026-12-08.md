# Closing survey - plan-c (output)

- **Date:** 2026-12-08
- **Surveyed revision:** `07d90af25bfea21fa413b54ffbe7a83740b76bbf` (branch `plan-c`, clean tree)
- **Scope surveyed:** everything plan-c added or changed: the PNG writer, the command line and
  settings, the render loop and progress line, and the tests and docs.
- **Method:** four independent read-only `ops-scout` sessions, one per area, run in parallel; then one
  independent read-only `ops-scout` cross-checking every finding claim by claim against the tree; then
  this note, written by the orchestrator from the saved returns. Nothing was fixed in this survey.

## Verdict against requirements 11 to 13

- **Requirement 11 (PNG, no external crate): PASS.** `src/png.rs` writes signature, one `IHDR`, exactly
  one `IDAT` holding a zlib stream of stored (uncompressed) deflate blocks, and `IEND`, with a CRC-32
  per chunk and an Adler-32 trailer. No crate, no build script, no real compression. Cross-check
  CONFIRMED, including known-vector checks of the checksum algorithms.
- **Requirement 12 (five options and defaults): PASS.** `--width`, `--height`, `--samples`,
  `--output <path>` and `--format png|ppm`; defaults 400 by 200, 16 samples, `render.png` and the
  format from the output file's extension; an explicit `--format` wins; an unknown option, bad value,
  unknown format or unknown extension prints the usage line and exits non-zero. Cross-check CONFIRMED.
- **Requirement 13 (progress line on standard error): PASS.** The render loop writes one overwriting
  integer-percentage line on standard error and terminates it with one newline; standard output stays
  empty and the image bytes are unchanged. Cross-check CONFIRMED.

No behavioral defect was found in any of the three requirements.

## Render evidence (surveyed revision)

```bash
~/.cargo/bin/cargo build --release
./target/release/toy-raytracer --width 80 --height 40 --samples 4 \
  --output /tmp/opencode/closing-survey.png 2>/tmp/opencode/closing-survey.err
```

- Exit status: 0.
- Standard output: 0 bytes.
- Standard error: 201 bytes, percentages rising `2%` to `100%`, last byte `0x0a` (newline).
- File: `/tmp/opencode/closing-survey.png`, reported by `file` as `PNG image data, 80 x 40,
  8-bit/color RGB, non-interlaced`, opened and observed showing the sphere over the blue-to-white sky
  gradient.

## Area 1 - PNG writer and format selection

- **1.1 Structure and checksums** (`src/png.rs:29`, `:50-62`, `:74-98`). Signature, one `IDAT`, stored
  blocks, per-chunk CRC-32 (`0xEDB88320`, init/final `0xFFFFFFFF`) and Adler-32 (mod 65521) are
  correct; zlib header `0x7801` is divisible by 31. Cross-check **CONFIRMED** (known vectors:
  CRC32("123456789")=`0xCBF43926`, Adler32("123456789")=`0x091E01DE`, CRC32("IEND")=`0xAE426082`).
- **1.2 Stored-block bound** (`src/png.rs:11`, `:52`, `:54-58`). Blocks are at most 65535 bytes and the
  ones' complement is computed on `u16`, so a full-length block yields `0x0000`. Cross-check
  **CONFIRMED**.
- **1.3 Filter bytes and stride** (`src/png.rs:25`, `:36`, `:38`). Filter byte 0 starts every row;
  stride `1 + 3*width` matches IHDR bit depth 8 and colour type 2. Cross-check **CONFIRMED**.
- **1.4 Format selection** (`src/main.rs:196-208`; `parse_format` `:187-193`). Explicit format wins,
  then extension `png`/`ppm`, else error. Cross-check **CONFIRMED**.
- **1.5 One output path** (`src/main.rs:213-218`). One `fs::write`; no other `fs::write`/`File::create`
  in `src/`. Cross-check **CONFIRMED**.
- **1.6 No dependency** (`Cargo.toml`, `Cargo.lock`, `src/png.rs:3`). Empty `[dependencies]`, no
  `build.rs`, only `std::io::Write`. Cross-check **CONFIRMED**.
- **1.7 Test checksum helpers are a verbatim copy** (`tests/cli.rs:274-299` equals `src/png.rs:73-98`;
  the first scout cited `tests/cli.rs:213-235` and the cross-check corrected the range). There is no
  independent known-vector assertion, so a shared algorithm error in writer and test would still pass
  the test. Cross-check **CONFIRMED**. See user-review item 3.
- **1.8 No jitter or gamma** (`src/main.rs:72-77`, `:87-89`). Requirement 5's jitter and gamma are the
  materials plan's; this plan's design rule 4 calls the identical-sample state the honest intermediate
  state. Cross-check **CONFIRMED**, out of scope.
- **1.9 Latent empty-input edge** (`src/png.rs:52`). `raw.chunks(MAX_BLOCK)` over empty input yields no
  deflate block, an invalid stream; unreachable because the command line admits no dimension below 2
  (`src/main.rs:169`) and the render always fills `width*height` pixels. Cross-check **CONFIRMED**,
  latent and unreachable; no action proposed.

## Area 2 - Command line and settings

- **2.1 Five options, defaults, precedence, errors** (`src/main.rs:23-28`, `:111-155`, `:196-208`,
  `:230-233`). Exactly the five arms; defaults as required; explicit format wins; unknown extension
  errors; every parse failure prints usage and exits non-zero. Cross-check **CONFIRMED**.
- **2.2 Exit statuses** (`src/main.rs:225-233`). 2 for a bad command line, 1 for a runtime write
  failure; requirement 12 only asks for non-zero. Cross-check **CONFIRMED**.
- **2.3 Rejection test is weaker than the contract** (`tests/cli.rs:77-96`). It asserts a non-zero exit,
  non-empty standard error and no output file, but not that the usage line is printed; no case covers a
  missing value, `--height`, a bad `--format` value or the defaults. The code does print the usage line.
  Cross-check **CONFIRMED**. See user-review item 2.
- **2.4 Guards on size and samples** (`src/main.rs:164-184`, reported against `:70-77`). Width and
  height at least 2 and samples at least 1 are the minimal guards for real divisions, not speculative
  defence. Cross-check **CONFIRMED**.
- **2.5 Message wording** (`src/main.rs:168`, `:179`, `:191`). `parse_format` says `unknown format: ...`
  while the others say `invalid value for ...`. Cosmetic only. Cross-check **CONFIRMED**.
- **2.6 Case-sensitive extension** (`src/main.rs:201-202`). `.PNG`/`.PPM` are rejected; consistent with
  the decided literal `png`/`ppm` values. Observation only. Cross-check **CONFIRMED**.
- **2.7 `allow(dead_code)` on `rng`** (`src/main.rs:8`). Predates this plan (`git blame` boundary
  `e1293ef`); `rng` is dead until the materials plan consumes it. Out of scope. Cross-check
  **CONFIRMED**.

## Area 3 - Render loop, progress line and output

- **3.1 Progress only on standard error** (`src/main.rs:80`, `:82`). `eprint!("\r{percent:3}%")` per
  row then one `eprintln!()`; the only other output calls are error paths (`:226`, `:231-232`); no
  `println!` or standard-output writer exists in `src/`. Cross-check **CONFIRMED**.
- **3.2 One writer, one write** (`src/main.rs:213-218`). One format branch into `Vec<u8>`, one
  `fs::write`. Cross-check **CONFIRMED**.
- **3.3 Image independent of progress; reproducible** (`src/main.rs:64-84`, `:70-77`). One ray per pixel
  averaged `samples` times; no randomness and no threads in the render path. Cross-check **CONFIRMED**.
- **3.4 No extra option or state** (`src/main.rs:39-43`, `:111-155`). `Settings` has exactly the five
  fields, parsed once. Cross-check **CONFIRMED**.
- **3.5 Doc-comment drift** (`src/main.rs:30`, `:37`, `:46`). All three open with a noun phrase, and the
  C3 frozen contract says every doc comment in `src/main.rs` opens with an imperative sentence. The
  cross-check **CORRECTED** this: the style guide requires noun phrases for types, so `:30` (`Format`)
  and `:37` (`Settings`) are correct and the C3 contract is over-broad there; only `:46`
  (`ray_colour`, a function: "The colour seen along a ray: ...") is real drift. See user-review item 1.
- **3.6 `allow(dead_code)` elsewhere** (`src/main.rs:8`, `src/hittable.rs:11`, `src/vec3.rs:22`).
  Pre-existing and consumed by other plans. Out of scope. Cross-check **CONFIRMED**.
- **3.7 Complexity and coverage observations.** The identical-ray recompute is the deliberate materials
  seam. The empty-standard-output and single-newline guarantees have no committed test because C3
  explicitly forbade a progress assertion; they rest on source inspection plus the survey render.
  The checksum-helper duplication is the same as 1.7. The unit tests emit progress noise to the test
  harness, which is harmless. Cross-check **CONFIRMED**.

## Area 4 - Tests and docs

- **4.1 `docs/requirements.md:3-4`** first paragraph is three sentences where the guide requires one
  sentence of at most 30 words. Pre-existing. Cross-check **CONFIRMED**. Defer (item 5).
- **4.2 `docs/requirements.md:35-36`** "PPM stays available" uses history-implying "stays". Pre-existing.
  Cross-check **CONFIRMED**. Defer (item 5).
- **4.3 British spellings in prose** (`tests/cli.rs:1` "behaviour", `tests/cli.rs:198` "colour type",
  `src/png.rs:34` "colour bytes", `src/main.rs:46`, `:62` "colour", `docs/requirements.md:8-9`
  "colour"). The guide requires American English; the `Colour` identifier is exempt. The spelling is
  repo-wide and matches the existing type and comments, so changing only new prose would be
  inconsistent. Cross-check **CONFIRMED**. Defer (item 6).
- **4.4 Exact zlib header pinned** (`tests/cli.rs:220`). The test asserts `0x78 0x01`, a writer choice
  not required by item 11. Cross-check **CONFIRMED** (judgment). Minor coupling; item 4.
- **4.5 Four-of-eight signature check** (`tests/cli.rs:113-115`). The format test checks only four
  signature bytes while `decode_png` checks all eight (`:166-170`). Cross-check **CONFIRMED**.
  Item 4.
- **4.6 Checksum helpers copied** (`tests/cli.rs:274-299` equals `src/png.rs:73-98`). Cross-check
  **CONFIRMED**. Item 3.
- **4.7 README fence tag** (`README.md:5`). The fence is tagged `sh`, which the guide's allowed list
  omits. Pre-existing except the command inside. Cross-check **CONFIRMED**. Defer (item 5).
- **4.8 Test budget respected.** Exactly three `#[test]` functions in `tests/cli.rs` (attributes at
  `:23`, `:76`, `:98`) and two adapted tests in `src/main.rs` (`:242`, `:249`); C3 added none.
  Cross-check **CONFIRMED** (attribute line numbers corrected).
- **4.9 No wording assertions.** No test asserts usage or error text; `rejects_...` checks only the
  exit, non-empty standard error and no file (`tests/cli.rs:88-93`). Cross-check **CONFIRMED**.
- **4.10 Clean checks.** The README example matches the parser; requirements items 11 to 13 match the
  code; the `gates.md:36` command is valid; the `mod rng` comment is present tense with no plan
  reference. Cross-check **CONFIRMED** for the named files, with the caveat that `hittable.rs:11` and
  `vec3.rs:22` still carry plan-referencing comments in pre-existing out-of-scope code.

## Out-of-scope observations

- **Stale workspace repository map.** `AGENT-INSTRUCTIONS/LOCAL/project.md:5` still lists `main.rs` as
  holding "output" and omits `src/png.rs`. The plan's phases did not own this file. Cross-check
  **CONFIRMED**.
- **Stale workspace domain rule text.** `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md:4` still says
  `src/main.rs` holds "the output"; the PNG writer now lives in `src/png.rs`. Cross-check
  **CONFIRMED**.
- **Shared `gates.md` fallback.** `AGENT-INSTRUCTIONS/LOCAL/gates.md:39` still offers
  `cargo run --release > /tmp/opencode/render.ppm`, which now writes an empty file here because a
  successful run writes only the image file. The file is shared by worktrees without a command line,
  so this is the sanctioned release deferral already recorded in `docs-pass.md`. Cross-check
  **CONFIRMED**.
- **Pre-existing plan-referencing comments.** `src/hittable.rs:11` ("the materials plan adds") and
  `src/vec3.rs:22` ("the geometry plan adds") mention plans in source comments. Other plans own these
  modules. Cross-check **CONFIRMED**.
- **Multi-plan requirements.** `docs/requirements.md` items 1 to 10 describe materials, seeded
  randomness, textures, planes, triangles and bounding boxes that this worktree does not implement;
  that is the finished multi-plan program, not a plan-c defect. Cross-check **CONFIRMED**.

## Unnecessary complexity, duplication, dead code, records, test bloat

- No unnecessary product complexity: no second output path, no compression, no crate, no extra option,
  no shared state, no progress option, no throttle, no callback.
- Duplication: only the test-side CRC-32/Adler-32 copies (1.7/4.6); the writer and PPM path are single.
- Dead code: `rng` is dead until the materials plan (2.7); the writer functions are all reachable.
- Redundant checks or records: none. The phase writes only the image the user names and keeps no
  receipt, log or copy; the survey note is the only plan record.
- Test bloat: three integration tests and two adapted unit tests, within the three-test budget. The
  ~150-line PNG decoder is substantial but is the dependency-free way to decode the writer's output.

## User-review list

1. **`src/main.rs:46` `ray_colour` doc comment** opens with a noun phrase where a function's doc comment
   must open with an imperative sentence. Fix: one prose line, no code.
2. **Rejection test does not assert the usage line** (`tests/cli.rs:77-96`). Fix: strengthen the
   existing assertion to require the usage line on standard error; no new test function.
3. **Test checksum helpers are copies of the product ones** (`tests/cli.rs:274-299`). Fix: add one
   independent known-vector assertion (for example the fixed IEND CRC-32 `0xAE426082`) inside the
   existing test so a wrong checksum cannot pass by agreeing with itself; no new test function.
4. **Minor test assertions** (`tests/cli.rs:113-115`, `:220`): check all eight signature bytes, and stop
   pinning the exact zlib header bytes (or leave the pin as a deliberate writer choice). Same edit as
   item 3, no new test function.
5. **Pre-existing documentation style** (`docs/requirements.md:3-4`, `:35-36`; `README.md:5` fence tag):
   defer to the release documentation pass.
6. **British spelling in prose** (`colour`/`behaviour`): a repo-wide house-style decision, not a plan-c
   change; defer to the release or leave as established house style.
7. **Stale workspace agent files** (`AGENT-INSTRUCTIONS/LOCAL/project.md:5`,
   `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md:4`): they omit `src/png.rs`; workspace-owned, for the
   release or the workspace owner to update.
8. **No action proposed:** `gates.md` fallback (already a release item in `docs-pass.md`),
   `allow(dead_code)` on `rng`/`hittable`/`vec3` (other plans), the latent empty-input PNG edge
   (unreachable), and the untested empty-stdout/newline guarantees (C3 forbade a progress test).

**Recommendation:** accept the survey and the image; run one small remediation unit for items 1 to 4
(prose and stronger assertions in existing tests, no new test function), and defer items 5 to 7 to the
release. Then run the user test.

## User acceptance

Accepted by the user on 2026-12-08 with this decision:

- The survey results and the rendered image are accepted.
- The four small follow-ups (user-review items 1 to 4) are approved for one remediation phase, with no
  new test function.
- Items 5 to 7 (pre-existing documentation style, British spelling in prose, and the stale workspace
  agent descriptions) are deferred to the release.
- The no-action items (the `gates.md` fallback already deferred in `docs-pass.md`, the
  `allow(dead_code)` sites owned by other plans, the unreachable empty-input edge, and the
  intentionally untested standard-output/newline guarantees) stay as recorded.
- No product behavior change was requested.
