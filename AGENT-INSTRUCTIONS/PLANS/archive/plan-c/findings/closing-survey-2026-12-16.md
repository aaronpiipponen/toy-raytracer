# Closing survey - plan-c (output) - 2026-12-16

Method: four parallel read-only area scouts (PNG writer, CLI/settings, render loop and
progress, docs/tests), then one independent cross-check scout over all findings, then this
note by the orchestrator. HEAD `29889c7` on branch `plan-c` (base `e180476`; commits
`899b592` PNG writer and command line, `29889c7` progress line). No UT row in this plan.

## Verdict

Requirements 11, 12 and 13 hold as built. No code defect and no drift from the plan's
decisions was found in any area; the cross-check scout confirmed every area pass
claim-by-claim. No remediation phase is needed. Items below are accepted-or-deferred
notes for the user, and one release item.

## Area results (all confirmed by the cross-check)

- **PNG writer** (`src/png.rs`): signature, IHDR (8-bit RGB, no interlace), exactly one
  IDAT, zlib header `0x78 0x01`, stored deflate blocks of at most 65535 bytes with LEN/NLEN
  and the final-block flag, Adler-32 trailer, CRC-32 per chunk, filter byte 0 per scanline.
  No dependency, no build script, no `unsafe`. Empty-raw input would emit no final block,
  but the CLI enforces width/height >= 2, so it is unreachable.
- **Command line** (`src/main.rs`): the five options, defaults 400x200, 16 samples,
  `render.png`; an explicit `--format` wins over the output extension (recorded in
  `autonomous-decisions.md`); unknown options, bad values, unrecognised formats and
  extensions print an error plus usage to standard error and exit non-zero; an unwritable
  path exits non-zero after rendering, with no fallback; standard output carries no image
  bytes; `write_ppm` stays reachable through `--format ppm` or a `.ppm` path; settings are
  resolved once. No upper bound on dimensions, as planned.
- **Render loop and progress**: one flushed `<done> / <height> rows` report on standard
  error per finished row, carriage-return overwriting one line, newline-terminated at the
  end; nothing on standard output or in the image file; `render(width, height, samples)`
  averages that many identical rays (no jitter or gamma - the materials plan owns those,
  per the plan's honest intermediate state); no randomness consumed, single-threaded.
  Closing stderr during a render panics loudly on the progress flush (`src/main.rs:82`),
  consistent with `eprint!` behaviour.
- **Docs and tests**: README example matches the real command line; requirements 11-13
  describe the built program; `AGENT-INSTRUCTIONS/LOCAL/gates.md` unchanged, its stale
  fallback sentence recorded in `docs-pass.md` (wording clarified in this survey to say
  rewrite as an explicit `--format ppm` command, not delete outright); test budget exactly
  3 added in C1 plus 2 adapted, 0 in C3; tests assert public behaviour, never usage wording
  or progress text; no plan ids in permanent files.

## Final gate run (orchestrator, HEAD `29889c7`, 2026-12-16)

- `cargo test` - 5 unit + 3 CLI tests pass.
- `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check` - pass.
- Default render `cargo run --release -- --output /tmp/opencode/sv-default.png` - exit 0;
  progress ends `200 / 200 rows` plus a newline on standard error. The file (240,283 bytes)
  was independently checked: chunk CRCs valid, zlib stream decompresses (240,200 raw bytes
  = 200 scanlines of 1 + 3*400), which also exercises the multi-block stored-deflate path
  that the 8x4 tests do not reach.
- Small render at 80x40 opened in the image reader: sphere over the blue-to-white sky
  gradient, as before.

## User-review list (accept or defer explicitly; none needs code change before release)

1. Coverage gaps accepted by design: the multi-block PNG path is proven by the
   orchestrator's default-size check above, not by a test; the test-side PNG decoder shares
   the writer's CRC/Adler formulas (structural decode is independent); defaults,
   missing-value, invalid `--format`, unwritable-path and empty-stdout behaviours are
   unasserted in `tests/cli.rs`; progress text is deliberately untested. Recommendation:
   accept as planned - the behaviours were each observed running during C1/C3 gates.
2. Requirement 5 (jittered samples, gamma 2) is not yet true of the binary; it belongs to
   the materials plan. Recommendation: accept - this plan states the intermediate state.
3. Three pre-existing future-work comments (`src/main.rs:7`, `src/vec3.rs:21`,
   `src/hittable.rs:10`) refer to later plans' work. Recommendation: leave them for the
   materials/geometry plans that own those files, as the advancers routed them.

## Release item

- REL rewrites the `gates.md` rendered-image fallback sentence as an explicit
  `--format ppm` command once this branch merges, clears `docs-pass.md`, and reruns the
  fast and rendered-image gates on the merged result.
