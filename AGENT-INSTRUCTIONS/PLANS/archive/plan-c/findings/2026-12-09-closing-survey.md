# Closing survey - output plan (2026-12-09)

Written by the plan orchestrator from the four saved area returns and the cross-check. Range
surveyed: `e180476..da97b27` (C1 at `72632ae`, C3 at `da97b27`).

## Scope and method

Binding survey method: one independent read-only `ops-scout` per area (PNG writer; command line and
settings; render loop and progress line; docs and repository invariants), run in parallel, then one
independent read-only `ops-scout` cross-checking every claim with evidence. No implementer or other
child wrote this note.

Saved returns:
- `findings/2026-12-09-survey-png-writer.md`
- `findings/2026-12-09-survey-cli-settings.md`
- `findings/2026-12-09-survey-render-progress.md`
- `findings/2026-12-09-survey-docs-invariants.md`
- `findings/2026-12-09-survey-cross-check.md`

## Verdict

The output plan is correct and complete at its tested head. No code defect, no missing required
behavior and no scope drift was found in the plan's own change. Requirements 11 to 13 hold: a
dependency-free stored-block PNG with CRC-32 and Adler-32, PPM still reachable; the five options
with their defaults, extension-derived format and explicit `--format` precedence, and non-zero usage
errors; a one-line row-progress report on standard error. `Cargo.toml` has no dependency, `src/` has
no `unsafe`, rendering is single-threaded and reproducible, every module has a `//!` line, and
standard output carries no image bytes.

The final image (`/tmp/opencode/plan-c-final.png`) is a 400 by 200 PNG rendered through the default
command line: a normal-shaded sphere over a blue-to-green sky/ground gradient, with the row progress
line observed on standard error. Normal shading is the expected pre-materials state; the materials
plan owns scattering, jitter and gamma.

## Fixed during the survey (plan and documentation only, no code)

- `full-plan.md`: compressed the completed C1 and C3 sections to short pointers to their
  `phases/done/` contracts, removing the finished execution detail and the C1 lines that contradicted
  binding rule 8 about `gates.md`.
- `docs-pass.md`: corrected the `gates.md` deferral so the release is told to delete the stale
  fallback sentence and keep the PNG command, and to write any retained PPM example with the real
  command line.
- `phases/done/C1-...md` and `phases/done/C3-...md`: dropped duplicated function signatures (the C1
  `render` signature was already superseded by C3); current source owns signatures.

## Known limitations (not defects at this head)

- The PNG non-final stored-block path (raw data over 65535 bytes, e.g. the 400 by 200 default) has no
  dedicated test; the 8 by 4 test image only exercises a single final block. The code was reviewed
  and the default-size render above produced a valid PNG. A dedicated test would be a fourth test
  function and needs user approval because C1 used the phase test budget.
- The rejection test asserts a non-empty standard error and a non-zero exit, not the literal usage
  line; the binary does print the usage line. Tightening it is optional test coverage.
- `#[allow(dead_code)]` on `mod rng` (`src/main.rs:8`), `HitRecord::point` (`src/hittable.rs:11`) and
  `Vec3::cross` (`src/vec3.rs:22`) is pre-existing base scaffolding for the materials and geometry
  plans, unchanged by this plan.

## Release carry-overs

- `docs-pass.md` holds one item: remove the stale rendered-image fallback sentence in
  `AGENT-INSTRUCTIONS/LOCAL/gates.md` on the integration branch.

## User-review list

1. Accept the survey result above, including the plan-documentation fixes made during it.
2. Accept `/tmp/opencode/plan-c-final.png` as the output plan's rendered result.

Accepted under this session's standing approval (the user pre-approved suggestions and asked for
fully autonomous work); the release (`/release`) remains the user's step.
