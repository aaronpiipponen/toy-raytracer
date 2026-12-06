# Z1 closing survey - 2026-12-06

Surveyed revision: `e000d66` on branch `plan-c`. Method: four
independent read-only area scouts, then one independent read-only cross-check scout over all
returns; this note was written by the plan orchestrator from the saved returns. Findings are
reported, not fixed, except the plan-record correction marked below, which the orchestrator made
under its own stale-plan-statement rule.

## Areas and files covered

1. PNG writer - `src/png.rs` against requirement 11 and the C1 done contract.
2. Command line and settings - `src/main.rs` (constants through `main`) against requirement 12, the
   C1 done contract and the recorded `--format` precedence decision.
3. Render loop, sampling and progress line - `src/main.rs` `render`/`run`/`main` against
   requirement 13 and the C3 done contract.
4. Docs and plan records - `README.md`, `docs/requirements.md` items 11-13,
   `AGENT-INSTRUCTIONS/LOCAL/gates.md`, and the plan folder against the code.

## Findings

- PNG writer: none. `src/png.rs:1-92` read against requirement 11 and the C1 done
  contract: the signature, the 13-byte `IHDR` (8-bit, colour type 2, no interlace), one
  `IDAT` with the `0x78 0x01` header, stored blocks of at most 65535 bytes with the
  16-bit length and complement, filter byte `0` per scanline, per-chunk CRC-32 and the
  Adler-32 trailer all check out; no crate, table, `unsafe` or compression.
- Render loop, sampling and progress line: none. `src/main.rs:60-89` and
  `src/main.rs:186-201` read against requirement 13 and the C3 done contract: one render
  loop, the same unjittered ray evaluated `samples` times per pixel, the `\r{completed}/{height} rows` write
  and flush per row, one terminating newline, standard error only, and the
  progress error propagated through `?`.
- Command line and settings: none attributable to this plan. `src/main.rs:23-42`,
  `src/main.rs:114-184` and `src/main.rs:203-218` read against requirement 12 and the C1
  done contract: the five options, the defaults, the minimums, repeated-option last-wins,
  extension-resolved format with an explicit `--format` winning, `error:` plus usage with
  exit 2, and `error:` with exit 1 all check out. The scout flagged
  `#[allow(dead_code)] mod rng;` at `src/main.rs:8-9` as unused code silenced by the attribute. It
  predates the plan (`git blame` e1293ef), the seeded generator it holds is required by
  `docs/requirements.md:19`, and `src/main.rs:7` says it exists for the scattering and sampling the
  other plans add. It is another plan's seam, not plumbing this plan parked. The same applies to the
  unused `HitRecord::point` (`src/hittable.rs:11-13`) and `Vec3::cross` (`src/vec3.rs:21-24`).
- Docs and plan records: one plan-record defect - the C1 scoped section said `active` at
  `full-plan.md:92` while the status table (`:18`) and `done/C1-png-writer-and-command-line.md:3`
  said `done`. Corrected in place by the orchestrator on 2026-12-06; it was a stale plan statement,
  not product behaviour. No other finding.

No product-code defect was found in any area.

## Cross-check result

The cross-check scout independently re-read the cited lines and reported every area claim as
SUPPORTED, including the PNG structure, the CLI defaults/limits/precedence/exit codes, the single
render loop and progress write, the docs accuracy, the status-table consistency and the acceptance
evidence. It disagreed with one orchestrator citation: a sentence said to exist in the C1 phase
document ("Leave `mod rng;` ... unchanged") is not in the surviving plan files, because the detailed
C1 phase was compressed into its done contract, which does not carry it. The underlying judgment
stands on `git blame` e1293ef, `docs/requirements.md:19` and `src/main.rs:7`; this note no longer
relies on the missing citation. The cross-check also noted that the C1 status correction is itself a
plan-file edit during Z1; the orchestrator's own stale-plan-statement rule authorizes it, and it
changed no product or documentation file. Two minor observations the area returns had understated
are recorded below.

## Deliberate or deferred items (not defects)

- `AGENT-INSTRUCTIONS/LOCAL/gates.md:39` stale fallback sentence - shared file, deferred to the
  release in `docs-pass.md`; that entry now also tells the release to replace the sentence with the
  real PPM command.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` repository map omits `src/png.rs` and lists modules other
  plans own - shared file, recorded in `docs-pass.md` for the release.
- No jitter, scattering or gamma in the render loop - the materials plan owns them; the C1/C3
  contracts record this seam.
- `docs/requirements.md` items 1-10 describe materials and geometry behaviour the current binary
  does not have - they are the finished-program spec owned by the materials and geometry plans.

## Observations, not defects

- The test PNG decoder in `tests/cli.rs` reimplements CRC-32 and Adler-32 the same way as the writer,
  so a shared algorithm error would not be caught by that test alone. The independent image reader
  opened the produced PNG successfully, which checks those values against a real decoder, so the
  weakness is covered in practice.
- The rejected-input integration test asserts a non-zero exit and a non-empty error but not the exact
  exit code 2 or the usage line; the default `render.png` output name is not asserted by a test. Both
  were verified manually in C1 and again in the acceptance run below and are consistent with the
  plan's rule not to test exact wording.
- `--output --width` consumes `--width` as the path and is then rejected for having no known
  extension, so it still fails loudly; not a defect.

## Not covered

- The fast gate was not rerun on this unchanged revision; the C3 receipt on `e000d66` is the code
  evidence.
- Very large images, an unwritable directory and a full disk were not exercised beyond reading the
  error path; no durable state is involved.
- The materials and geometry areas named in `docs/requirements.md` were out of this plan's scope.

## Acceptance evidence (run on `e000d66`)

- `cargo run --release --quiet -- --output /tmp/opencode/z1-accept.png`: exit 0, standard output
  0 bytes, standard error 200 carriage-return-updated `n/200 rows` fragments ending in exactly one
  newline; the 400 by 200 PNG opened and showed the sphere over the sky.
- `cargo run --release --quiet -- --format ppm --output /tmp/opencode/z1-accept.ppm`: exit 0, file
  starts `P3\n400 200\n255`.
- `cargo run --release --quiet -- --width 1 --output /tmp/opencode/z1-bad.png`: exit 2, `error:
  --width must be at least 2` plus the usage line on standard error, no output file created.
