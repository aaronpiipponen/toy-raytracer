# Closing survey - output plan

- **Date:** 2026-12-06
- **Surveyed range:** `e180476..9167690` on branch `plan-c`
- **Head surveyed:** `9167690`
- **Worktree:** clean at survey start

## Release merge resolution

The pair is `plan-a-A3+plan-c-Z1`; plan-c leads. The shared design is
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`.

Plan-c makes no product change. C1 and C3 already provide the merged
`render(width, height, samples) -> io::Result<Vec<Colour>>`, the `\r<percent>%` progress line on
standard error, the terminating newline, `pub(crate) to_byte`, the PNG writer, the five command-line
options and the defaults `DEFAULT_WIDTH = 400`, `DEFAULT_HEIGHT = 200`, `DEFAULT_SAMPLES = 16` and
`DEFAULT_OUTPUT = "render.png"`.

Plan-a's A3 adds the jittered sample loop on branch `plan-a`: each pixel averages `samples` rays,
each sample draws `u` and `v` from one `Rng::new(SEED)` inside the pixel cell, and the same generator
feeds every material bounce. Plan-a's interim branch keeps `render(...) -> Vec<Colour>`, PPM on
standard output, its own `WIDTH`, `HEIGHT` and `SAMPLES` constants and a private `to_byte`.

At the release merge `src/main.rs` resolves to the shared target: the `io::Result` render signature,
one `Rng::new(SEED)` shared by jitter and bounces, the row progress line, `pub(crate) to_byte`, the
plan-c defaults, and `SEED` plus `MAX_BOUNCES` from plan-a. Plan-a's `WIDTH`, `HEIGHT` and `SAMPLES`
constants are dropped. `tests/cli.rs` stays as plan-c wrote it. In `src/main.rs`,
`the_top_row_is_sky` and the A3 determinism test `rendering_twice_with_the_same_seed_gives_the_same_pixels`
are adapted to the `io::Result` return with `.expect("render the scene")`.
`the_center_pixel_shows_the_sphere_facing_the_camera` does not survive.

The release-merge obligation: merge the two branches, resolve `src/main.rs` to that target, and keep
every other file from its owning plan. No other file conflicts.

## Survey findings

### Result against the requirements

Plan-c's work meets requirements 11 to 13 with no product defect found. The PNG writer produces a
valid 8-bit RGB PNG with one `IDAT` of zlib-wrapped stored deflate blocks, per-chunk CRC-32, an
Adler-32 trailer and a filter byte per scanline. The five command-line options, their defaults, the
explicit-`--format` precedence and the non-zero usage error all behave as requirement 12 states. The
progress line on standard error satisfies requirement 13. The three hard invariants hold: no
dependency, reproducible output, single-threaded with no `unsafe`.

### Confirmed findings

Each was checked claim by claim by the independent cross-check against the code.

1. **Test oracle duplicates the writer's checksums (minor, proof weakness).**
   `tests/cli.rs:42-65` copies `crc32` and `adler32` byte for byte from `src/png.rs:78-102`, and
   `tests/cli.rs:89` and `:135` compare the writer's checksums with those copies. A wrong polynomial
   copied into both places would still pass, so the test proves self-consistency, not correctness.
   The writer itself is correct: the cross-check computed the standard vectors (`0xCBF43926` and
   `0x091E01DE`). Risk: a checksum error could ship green. A fixed test vector would close it.
2. **The rejection test does not prove the usage line (minor, coverage gap).**
   `tests/cli.rs:227` asserts only that standard error is non-empty. Requirement 12
   (`docs/requirements.md:39`) says a usage line is printed, and `src/main.rs:211` prints it, but a
   regression that dropped the usage line would still pass. The product is correct.
3. **A successful render's empty standard output is not asserted (minor, coverage gap).**
   The success paths at `tests/cli.rs:187`, `:204`, `:241` and `:249` never check
   `stdout.is_empty()`. Design rule 5 and the C1 contract say an image goes only to the file. Risk:
   accidental stdout leakage into a pipe would go unnoticed.
4. **The default `render.png` is never exercised (minor, coverage gap).**
   Every test supplies `--output`. The default path works by inspection (`src/main.rs:23-28`,
   `parse_args`), and the three-function cap made this an accepted omission.
5. **The multi-block PNG path is not exercised (minor, coverage gap).**
   The only PNG render is 8 by 4, so the raw data is 100 bytes and only one stored block is written.
   The `offset + 65535` branch and the non-final block flag in `src/png.rs:51-63` never run under
   test. The code is simple and correct by inspection.
6. **The decoder does not enforce chunk order (minor, proof gap).**
   `decode_png` in `tests/cli.rs:77-113` dispatches on chunk type and records fields wherever it sees
   them, so an `IDAT` before `IHDR` would pass. The writer's order is correct.
7. **The C3 frozen contract misstates the first row's share (minor, documentation).**
   `done/C3-progress-line.md:8` says the first row shows "`1%`-or-less"; the implemented formula
   `(height - row) * 100 / height` gives `100 / height`, which is 2% at height 40 and 50% at height
   2. The formula matches requirement 13; only the prose is wrong, and a future verifier could
   wrongly report a failure at a small height.
8. **The deferred `gates.md` instruction is ambiguous (minor, documentation).**
   `AGENT-INSTRUCTIONS/LOCAL/gates.md:39` is the only PPM command there, and `docs-pass.md:6-10`
   says to delete that sentence while "keep the PNG command and the PPM command". The release needs
   one clear instruction: replace the fallback sentence with a PPM command through the real
   interface (`cargo run --release -- --format ppm --output /tmp/opencode/render.ppm`), not delete
   the only PPM line.

### Claims the cross-check judged overstated or not defects

- The two whole-image memory copies (`src/png.rs:71-74`, `src/main.rs:192-197`) are real but the
  plan's carry-overs rule out size and speed optimisation, so they are not worth acting on.
- Rejecting an uppercase `.PNG` extension (`src/main.rs:182-186`) is not a defect: requirement 12 is
  silent about case, and the choice is consistent and documented.
- The `#[allow(dead_code)] mod rng;` at `src/main.rs:7-9` predates plan-c and is the materials
  plan's seam, not plan-c plumbing.

### Out-of-scope observations

- `AGENT-INSTRUCTIONS/LOCAL/gates.md` still carries the fallback sentence that is now false in this
  worktree. It is deliberately deferred to the release and recorded in `docs-pass.md`.

### Complexity, duplication, dead code and records

No unnecessary module, second output path or dead production code was found. `to_byte` is shared by
both writers. The only duplication is finding 1, which is test code. The progress line is transient
standard-error output; the plan keeps no receipt, log, hash or copy of the image, and the only
retained artifact is this note.

### Test budget

C1 added 3 test functions and adapted 2, at the cap; C3 added 0 and adapted 2. No quota-driven
packing, no test of private helpers, wording or cadence. `--samples` and the output-format behaviour
are covered.

### Documentation

The README run example matches the real command line. `docs/requirements.md` items 11 to 13 remain
true; item 5 (jitter, gamma) describes the materials plan's target and is not this plan's drift. The
two documentation items above (7, 8) are the only inaccuracies found.

### Drift from the plan's decisions

None. Options resolve once, explicit `--format` wins, PPM stays reachable, standard output stays
clean, rendering is reproducible, and no jitter, scattering or gamma was added here: the materials
plan owns those, and the shared design records how the release merge joins the two.

### Rendered-image observation

`cargo run --release -- --output /tmp/opencode/survey-final.png` exited 0 with empty standard
output; standard error held the `\r<percent>%` progress sequence ending in `100%` and a newline. The
file is a 400 by 200 8-bit RGB PNG showing the scene's normal-coloured sphere over the green ground
and the blue-to-white sky. That is the expected honest intermediate state for this plan, before the
materials plan adds scattering, jitter and gamma.

### User-review list

Nothing here needs a phase of its own. These small items are offered for the release or a later
pass; none is fixed in this survey:

- Add a fixed CRC-32 and Adler-32 test vector so the PNG checksums are not proven by the writer's own
  code (finding 1).
- Assert the stable `usage:` prefix and an empty standard output on success (findings 2 and 3).
- Correct the "`1%`-or-less" sentence in the C3 done contract (finding 7).
- Rewrite the `docs-pass.md` PPM instruction as a replacement command rather than a deletion of the
  only PPM line (finding 8).
