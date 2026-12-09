# Survey - docs and repository invariants (2026-12-09)

Read-only `ops-scout` area return for plan-c's closing survey.

## Verdict

Plan deliverables are correct; no plan-c regression. Two plan-hygiene issues (C1-vs-`gates.md`
contradiction; `docs-pass.md` wording) and one pre-existing out-of-scope invariant note.

## Evidence

- `README.md:3` describes the product only; `README.md:6` `cargo run --release -- --output image.png`
  matches `src/main.rs:28` and the `--output` parser (`src/main.rs:134`); no plan/history text.
- Requirement 11: `src/png.rs:15,21,28,30-31,34,35,37,55-63,66-89`; PPM reachable via
  `src/main.rs:204`/`--format ppm`.
- Requirement 12: options at `src/main.rs:126-137`; defaults `:23-26`; extension `:179-191`;
  explicit wins `:180-182`; errors `:218-222`; bounds `:127-133`.
- Requirement 13: `src/main.rs:83-86` progress on the passed writer; `:194,199` `io::stderr()`;
  final newline `:87`; nothing on stdout.
- `Cargo.toml:6` empty deps; `Cargo.lock` only `toy-raytracer`; no `unsafe`, no threads; every
  `src/*.rs` starts with `//!`.
- Plan state: `full-plan.md:18-22` C1 done, C2 not applicable, C3 done, SV/REL ready; both
  `phases/done/` contracts exist; `docs-pass.md:6-10` one `gates.md` deferral; `gates.md:36` PNG
  command valid.
- `gates.md:39` fallback is false on this branch but is the recorded release deferral.

## Findings

- Medium, pre-existing, not plan-c: `#[allow(dead_code)]` parks plumbing at `src/main.rs:8`
  (`mod rng`), `src/hittable.rs:11` (`HitRecord::point`), `src/vec3.rs:22` (`Vec3::cross`), all from
  base `e1293ef`. Materials/geometry scaffolding; plan-c created none.
- Low, documentation only: the C1 scoped section in `full-plan.md` (lines ~110, ~124-125, ~140)
  says C1 updates / must not leave `gates.md` stale, contradicting binding rule 8 (`:64-68`) and
  `docs-pass.md`; actual execution left `gates.md` unchanged.
- Out-of-scope wording: `docs-pass.md` says keep "the PNG command and the PPM command", but the PPM
  command is the fallback sentence being deleted.

## Out of scope

- `docs/requirements.md` items 5-10 are not met on this branch; materials/geometry plans own them.
