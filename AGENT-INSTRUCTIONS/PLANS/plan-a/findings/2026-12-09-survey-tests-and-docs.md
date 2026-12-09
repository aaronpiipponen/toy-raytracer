# Survey area: tests and documentation (2026-12-09)

Read-only ops-scout return for the plan-a closing survey, range `e180476..c55141a`.

## Answer

Test coverage is necessary, meaningful and within budget: all 12 tests exercise public behavior or the
requirements (materials' scattering rules, reproducibility, geometry distances, sky row), none test
private helpers or wording, and the counted deltas exactly match the contracts - A1 3 added / 1
deleted (`the_center_pixel_...` removed, three material tests added), A2 3 added / 0 deleted, A3 2
added / `the_top_row_is_sky` adapted. `docs/requirements.md` items 1-6, `README.md`, and the
repository map all match the implemented behavior. The one live rule-13 issue is the pre-existing
`src/vec3.rs:21` plan reference, already identified and soundly deferred in `docs-pass.md`; nothing
else was wrongly skipped. All gates (`cargo test`, `fmt --check`, `clippy -D warnings`) pass. Overall:
none (no defect), with two minor observations.

## Test accounting (actual vs contract)

| Phase | Contract | Actual (git) | Verdict |
|---|---|---|---|
| A1 `42cd756` | 3 added / 1 deleted | +diffuse, +metal-reflect, +metal-absorb; -`the_center_pixel_shows_the_sphere_facing_the_camera` | accurate |
| A2 `e132750` | 3 added / 0 deleted | +TIR, +entering-refraction, +grazing-schlick | accurate |
| A3 `c55141a` | 2 added / 1 adapted | +sample-count, +same-seed-render; `the_top_row_is_sky` re-signed `render(16,8,SAMPLES)` | accurate |

Base 5 tests -> HEAD 12 (5 - 1 + 3 + 3 + 2). A3 contract's "three tests in `src/main.rs mod tests`"
matches `src/main.rs:130-148`.

## Evidence

- Test functions (HEAD): `src/main.rs:131,137,144`; `src/material.rs:132,153,175,199,217,238`;
  `src/rng.rs:30`; `src/sphere.rs:61,76`. All names describe behavior; no plan/phase tokens.
- No private-helper tests: `reflect`/`refract`/`reflectance`/`random_unit_vector`
  (`src/material.rs:96-124`) are only reached through `scatter`; `assert_close` (`src/material.rs:189`)
  is a helper, not a test.
- No wording/error-text tests; no duplicated cases - the three metal/glass tests split distinct
  branches (reflect, absorb, TIR, entering refraction, Schlick grazing), each an explicit requirement
  item (`docs/requirements.md:11-16`).
- `cargo test` -> 12 passed; `cargo fmt --check` -> exit 0; `cargo clippy -- -D warnings` -> clean.
- Requirements vs code: item 1 (`src/main.rs:25,33,45`), item 2 (`src/material.rs:30-33`), item 3
  (`src/material.rs:50-58`), item 4 (`src/material.rs:74-93`), item 5 (`src/main.rs:26,87-92,98-99`),
  item 6 (`src/main.rs:82`, `src/rng.rs:8-22`) - all faithful.
- `README.md:3,6` matches the PPM-to-stdout behavior of `src/main.rs:121-123`.
- Repository map `AGENT-INSTRUCTIONS/LOCAL/project.md:5` names `src/material.rs` with the Material
  trait and diffuse/metal/glass - accurate.
- Module headers present on every `src/*.rs`; public doc comments accurate (`camera.rs:14,30`,
  `hittable.rs:9,19,23`, `material.rs:8,17,36,61`, `rng.rs:19`, `vec3.rs:82`, `main.rs:28,78`).
- `docs-pass.md:3` correctly identifies `src/vec3.rs:21` as the only permanent-file plan reference;
  grep over `src/ docs/ README.md Cargo.toml` confirms it.

## Minor observations (not defects)

- **`src/vec3.rs:21` plan reference is live in the tree.** Pre-exists the plan (added in `e1293ef`),
  not introduced here, and `docs-pass.md` tracks it for release. The deferral rationale is sound:
  `cross` is used by the geometry plan, and `src/` edits are scope-locked. Minor, correctly deferred.
- **`src/sphere.rs:1` module header is terse** (`//! Spheres.`) - literal compliance with "says what it
  holds," thinner than other modules. Minor/style.
- **`the_same_seed_renders_the_same_pixels` (`src/main.rs:144`) overlaps
  `the_same_seed_gives_the_same_sequence` (`src/rng.rs:30`)** at another layer. Acceptable: render-level
  reproducibility is the user contract (requirement 6) while the rng test covers the generator; and
  `the_sample_count_changes_the_averaged_pixels` (`src/main.rs:137`) is somewhat weak (it proves the
  parameter changes output, not the division). Both are within the per-phase cap and justified.

## Out-of-scope observation

- `project.md:5` describes `main.rs` as holding "the command line" and "output", which the output plan
  (not done) will add; today `main.rs` writes PPM to stdout with no CLI. Forward-looking map text,
  outside the materials plan's scope.

## Unknowns

- `AGENT-INSTRUCTIONS/LOCAL/project.md` lives in the shared workspace root (not the `plan-a` git
  worktree), so it could not be diffed against `e180476` to confirm the materials-plan edit itself;
  only its current text was verified accurate.
