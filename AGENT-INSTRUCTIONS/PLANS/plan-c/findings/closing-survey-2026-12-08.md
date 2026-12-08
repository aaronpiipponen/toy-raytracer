# Closing survey - plan-c (output)

- **Date:** 2026-12-08
- **Branch:** `plan-c`
- **Survey round:** the whole branch, `e1293ef..8b6c026` (one round; no earlier survey note exists).
- **Areas and files:** the PNG writer (`src/png.rs`); the command line and settings
  (`src/main.rs:23-42`, `:85-168`, `:195-221`, `tests/cli.rs`); the render loop, output and progress
  line (`src/main.rs:44-83`, `:170-204`); tests, docs and drift (every `#[cfg(test)]` module,
  `tests/cli.rs`, `docs/requirements.md`, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/project.md`,
  `AGENT-INSTRUCTIONS/LOCAL/gates.md`, `docs-pass.md`).
- **Method:** one read-only scout per area in parallel, then one independent read-only cross-check of
  every claim with evidence. Nothing was fixed in this survey.

## Image result

Rendered once through the real command line at head `8b6c026`:

- `--width 80 --height 40 --samples 4 --output <png>`: exit 0, standard output 0 bytes, one standard
  error line ending `100%\n`, PNG opened and shows the sphere over the blue-to-white sky gradient.
- `--width 16 --height 8 --samples 2 --format ppm`: PPM SHA-256
  `a71cecd23226f045a2de92238d4c1d872dc34a8316103526655eafca5d4b56c5`, matching the C1 reference;
  the named pixel lines `4` (`165 201 255`), `76` (`145 109 253`) and `131` (`129 255 128`) match.
- Default run (`--output <png>` at 400 by 200, 16 samples): the four-block PNG decodes with Python
  `zlib` and a standalone chunk walk - chunk CRCs, the 13-byte `IHDR` 400 by 200 8-bit truecolour
  RGB, the zlib stream and the raw scanline length all check out - and it opens as the same scene.

Requirements 11, 12 and 13 are met on this branch. Requirement 5's jitter and gamma-2 correction are
the materials plan's work (shared design `PLANS/shared/plan-a-A2+plan-c-C3.md`), and item 14's fast
gate passed at the tested head.

## Findings

### Duplication

- **Test checksum helpers copy the product algorithms.** `tests/cli.rs:281-303` (`crc32`,
  `adler32`) is a byte-for-byte copy of `src/png.rs:80-101`, so the PNG test's CRC and Adler
  assertions (`tests/cli.rs:193`, `:238`) check the writer against its own algorithm, not an
  independent vector. A wrong constant would pass the test. Severity: medium. Independent evidence
  exists outside the committed test: the C1 review and this survey decoded the output with Python
  `zlib`, which validates chunk CRCs and the Adler trailer against a separate implementation.
- **`--width` and `--height` repeat one parsing shape.** `src/main.rs:97-109` (and `--samples` at
  `:111-116`) repeat fetch/`parse_usize`/minimum-check logic; a small helper would remove the copy.
  Severity: low.

### Unproven required behavior (test coverage)

- **Defaults are never exercised.** Every successful test run passes `--width`, `--height`,
  `--samples` and `--output` (`tests/cli.rs:29-35`, `:66-72`, `:123`, `:136`, `:146-152`); the only
  output-only call (`:165`) is the expected-failure `.jpg` case. Requirement 12's 400 by 200,
  16-sample, `render.png` defaults rest on reading `src/main.rs:23-26` only. Severity: medium/low.
- **Rejected input is not pinned to the usage line or exit code 2.** `tests/cli.rs:98-111` asserts
  non-zero status, non-empty standard error and no file, not `status.code() == Some(2)` and not the
  usage line (`src/main.rs:28`, `:215-219`). Severity: low.
- **The multi-block stored-deflate path has no committed test.** `src/png.rs:55-68` chunks the raw
  scanlines at 65535 bytes; the only PNG test renders 8 by 4 (`tests/cli.rs:29-35`), one block, while
  the default 400 by 200 needs four. The path is exercised by the default render above and decodes
  correctly, but no test covers it. Severity: medium.

### Contract nuance (minor)

- **A repeated option with an invalid earlier value fails at the first value.**
  `src/main.rs:97-102` validates each `--width` value inside the loop, so `--width 1 --width 4`
  errors on `1` instead of letting the last valid value win. For valid repeats the last value wins as
  the C1 contract states. Failing any bad value is consistent with requirement 12's "bad value"
  rule, so this is a nuance, not a defect. Severity: low.

### Stale docs

- **The repository map omits the new module.** `AGENT-INSTRUCTIONS/LOCAL/project.md:5` lists this
  branch's modules but not `src/png.rs`, which exists at head. The other missing names (`aabb.rs`,
  `plane.rs`, `triangle.rs`, `material.rs`) are other-branch modules and are expected. This is the one
  source-of-truth doc the plan's change made wrong: `AGENTS.md` asks for such a source to be updated
  in the change that makes it wrong, and it was not. The file is shared by every worktree. Severity:
  low. Reported, not fixed.
- **The release entry names a PPM command that does not exist.**
  `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md:6-10` says the release should delete the fallback
  sentence and "keep the PNG command and the PPM command", but
  `AGENT-INSTRUCTIONS/LOCAL/gates.md:35-39` holds one PNG command and that fallback sentence; deleting
  it leaves no PPM command in the file. The intended release action needs stating. Severity: low.

### Drift from the user's decisions or done contracts

- **A plan-referencing comment survives in `src/main.rs`.** Line 7 says "Seeded randomness for the
  scattering and sampling the plans add", and the shared design's merged target
  (`PLANS/shared/plan-a-A2+plan-c-C3.md:20`) requires a bare `mod rng;` with no plan-referencing
  comment. The line is pre-existing on `main` and the `#[allow(dead_code)]` beside it is this branch's
  sanctioned placeholder; the release merge removes both. Severity: low, release-resolved.
- No drift was found in the C1 or C3r frozen contracts: the code matches every contract line checked,
  the 8 test functions match the budget (3 added by C1, 0 by C3r), the test names and comments state
  current behavior, and `docs/requirements.md` items 11 to 13 match the code.

## Out-of-scope observations

- `src/hittable.rs:10` and `src/vec3.rs:21` carry plan-referencing comments. Both lines exist at
  `e1293ef`, in files plan-c did not touch; they belong to the geometry and materials plans.
- The two `render` unit tests emit transient progress bytes on standard error by design, since they
  call `render`; no test asserts the wording or cadence, which the phase required.

## User-review list

Nothing here is big enough to need a phase of its own. The items that need a user decision, each with
the survey's recommendation:

1. **Repository map omission** (`AGENT-INSTRUCTIONS/LOCAL/project.md:5`): add `png.rs` to the map.
   Recommendation: fix it now as a one-line workspace-doc edit, since the module exists on this
   branch and will exist after the release; it is shared by other worktrees, so it is the user's call.
2. **Test coverage gaps** (defaults, usage line and exit code 2, multi-block deflate): the phase's
   test budget is spent, so no extra test function may be added without approval. In fact the
   behavior is verified manually above. Recommendation: accept the gaps for this hobby change, or
   approve one small remediation that widens the existing PNG test to a multi-block size and pins the
   usage line and exit code in the existing rejection test, adapting tests rather than adding any.
3. **`docs-pass.md` release wording**: state what the release should delete and whether a separate PPM
   command should be kept. Recommendation: the release deletes the fallback sentence only; the PNG
   command and `.ppm` usage through `--output` already cover PPM.
4. **Test-side checksum duplication**: Recommendation: accept it; the external decode proves the
   writer, and independent fixed vectors would add more test machinery than this project needs.

Nothing in this note was fixed. The plan is not closed; it waits for the user's acceptance of this
survey, then the user test (`UT`).
