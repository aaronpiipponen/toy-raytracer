# Survey area: hard invariants and repository hygiene (2026-12-09)

Read-only ops-scout return for the plan-a closing survey, range `e180476..c55141a`.

## Answer

Hard invariants and repository hygiene pass at `c55141a`: `Cargo.toml` has no dependencies, `src/`
contains no `unsafe` and no threading, all randomness comes from the single seeded `Rng` in
`src/rng.rs` with `SEED = 7`, and two renders from the HEAD build are byte-identical. The range
`e180476..c55141a` is four linear commits, all on `plan-a`, touching only `src/`; there are no
merges/squashes, no tracked generated files, `AGENT-INSTRUCTIONS/` and `AGENTS.md` are ignored, and the
working tree is clean. The phase done-contracts match the code; the only drift is the release
carry-over's wording that the face-side merge changes "only" A2's entering test. The cross-plan risk is
recorded in plan-a, but understated and one-sided (plan-b lists no carry-over).

## Findings by severity

**Drift - release carry-over understates the face-side reconciliation.**
`full-plan.md:77-79` and `phases/done/A2-glass.md:38-40` say an outside hit is unchanged, "so the
release changes only A2's inside-hit test to use `front_face`". But B1 makes `HitRecord.normal` itself
ray-facing (`plan-b/phases/B1-...md`, the `HitRecord::new` definition sets
`normal = if front_face { outward_normal } else { -outward_normal }`). Glass at HEAD also flips a local
normal on leaving: `src/material.rs:75-76`. Against a ray-facing `hit.normal`, `-hit.normal` on a
leaving hit points with the ray, so the release must drop that flip (`let normal = hit.normal;`) as
well as switch `entering` to `front_face`. Changing only the test would invert the leaving-hit normal
and break glass. Fix the carry-over wording (docs, not code) before release.

**Minor / out-of-scope - one-sided cross-plan record.** plan-a records the seam, but
`plan-b/full-plan.md` ends with "Carry-overs: None", and its B1 notes `src/main.rs` normal-colouring
"keeps working" - already false at plan-a HEAD (`src/main.rs` scatters by material). The release must
own this seam; plan-b does not record it. Real risk, but not plan-a's defect.

**Minor / out-of-scope - repository-map wording.** `AGENT-INSTRUCTIONS/LOCAL/project.md:5` describes
`main.rs` as holding "the command line", which does not exist yet; forward-looking text owned by the
output plan.

**None** for the core invariants: no dependency, no `unsafe`, single-threaded, one seeded RNG, clean
deterministic renders, clean and linear history.

## Evidence

- `Cargo.toml:6` - `[dependencies]` empty; `Cargo.lock` contains only `toy-raytracer`.
- `grep -rn unsafe src/` -> no matches; `grep -rn "thread|spawn|rayon|par_iter|Mutex|Arc" src/` -> no
  matches.
- `src/main.rs:24` `const SEED: u64 = 7;`, `src/main.rs:82` `Rng::new(SEED)`, `src/main.rs:88-90`
  jitter/scatter draws; `src/rng.rs:8-22` the only RNG, xorshift64*, no external source.
- `cargo build` -> Fresh; two consecutive `./target/debug/toy-raytracer` runs -> identical md5.
- `git rev-list --count e180476..c55141a` -> 4; commits `42cd756`, `3d03316`, `e132750`, `c55141a`;
  `git log --merges` -> none.
- `git show --name-only` per commit -> only `src/*`; `git diff --name-only e180476..c55141a | grep -v
  '^src/'` -> none.
- `git status --porcelain` -> empty; `git branch --contains c55141a` -> only `plan-a`;
  `git status --ignored` -> `AGENT-INSTRUCTIONS`, `AGENTS.md`, `target/` ignored.
- `git ls-files` -> `.gitignore`, `Cargo.lock`, `Cargo.toml`, `README.md`, `docs/requirements.md`,
  `src/*` only; no `.ppm`/`.png`/scratch tracked.
- `src/material.rs:75-76` and B1's `HitRecord::new` - the leaving-normal flip evidence above.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/full-plan.md` Carry-overs section -> "None"; `B1-...md` current-state
  section -> `main.rs` normal-colouring.
- Phase contracts vs code: A1 `material.rs` trait/Lambertian/Metal/`reflect`/`random_unit_vector`
  present; A2 `Dielectric`/`refract`/`reflectance`/scene glass; A3 `SAMPLES=16`,
  `render(width,height,samples)` and the two new tests - all match.
- `full-plan.md:16-22` status table - A1-A3 `done` with existing phase files, `SV`/`REL` `ready`.
- `project.md:5` - every named module exists in `src/`.

## Unknowns

- Did not run `cargo test`/`clippy`/`fmt`; the tests/docs scout reports 12/12 and gates green.
- B1 is `active` on plan-b, so the exact merged glass code cannot be checked; the drift assessment
  assumes B1 lands as currently specified.
