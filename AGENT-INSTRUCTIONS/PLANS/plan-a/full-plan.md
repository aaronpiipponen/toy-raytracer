# Materials Plan

> **Status:** scoped forward plan on branch `plan-a`.
> **Scope:** materials and how rays scatter: diffuse, metal and glass, the bounce limit, samples per
> pixel and gamma correction (`docs/requirements.md` items 1 to 6).
> **Out of scope:** new shapes, face sides and texture coordinates, bounding boxes (the geometry
> plan); the PNG writer, the command line and progress output (the output plan).
> **Target:** a correct, small hobby raytracer.
>
> **How to use this plan:** expand exactly one phase into an implementation-grade phase from
> current code before coding. The user-test phase is never detailed.

## Phase status

| Phase | Title | Status | Gate level | Depends on | Phase file | Exit state | Move-on gate |
|---|---|---|---|---|---|---|---|
| A1 | Diffuse and metal materials | done | standard | - | phases/done/A1-diffuse-and-metal-materials.md | every object has a material and rays bounce by it | gates green, rendered image shows matte and metal spheres |
| A2 | Glass | done | standard | A1 | phases/done/A2-glass.md | a glass sphere refracts | gates green, rendered image shows a glass sphere |
| A3 | Samples per pixel | done | standard | A1 | phases/done/A3-samples-per-pixel.md | each pixel averages jittered samples | gates green, edges are smooth in the rendered image |
| Z1 | Closing survey and user acceptance | done | minimal | A1 + A2 + A3 | phases/done/Z1-closing-survey-and-user-acceptance.md | the plan's changes surveyed; the user accepts the image | the user accepts the survey findings and the rendered image |
| UT | User test | ready | - | - | - | the user ran /user-test; its one approved non-interactive problem (P1) has remediation phase U1 | U1 is done, then this row is marked done |
| U1 | User-test command path | active | minimal | - | phases/U1-user-test-command-path.md | the seed and the stories use a command the tester shell can run | each quoted command exits 0 under `/bin/sh`, then UT is marked done |

## How to implement this plan

Read `docs/requirements.md` and the code a phase touches before detailing it. Never invent a name.
Commit whenever useful. Run the fast gate in `AGENT-INSTRUCTIONS/LOCAL/gates.md`.

## Binding design rules

- A material is a trait, `Material`, in a new `src/material.rs`: given the incoming ray and the
  hit, it returns the attenuation and the scattered ray, or nothing when the ray is absorbed.
  Objects share materials as `Rc<dyn Material>`.
- The hit record carries the material of the object that was hit, so the render loop can scatter
  without knowing the object.
- All randomness uses `src/rng.rs` with a fixed seed.
- The hit record's shape is shared with the geometry plan and settled in
  `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`: `normal` always faces the ray, `front_face`
  records the face side, and `HitRecord::new` is the only constructor. A2 carries this branch's half
  (`front_face` and the ray-facing normal; no `u`, `v`, no constructor) so glass works unchanged
  after the release merge. Glass tells entering from leaving from `front_face`, and adds no face flag
  of its own.

## Starting state

`src/main.rs` colours a hit by its normal; there is no material and no bounce. `HitRecord` in
`src/hittable.rs` holds `t`, `point` and `normal`; `Sphere` in `src/sphere.rs` holds a centre and a
radius. `src/rng.rs` exists and is unused.

## Scoped phases

### A1 - Diffuse and metal materials

`src/material.rs` with the `Material` trait and two materials, diffuse (`Lambertian`, an albedo)
and metal (`Metal`, an albedo and a fuzz factor). `HitRecord` gains the hit object's material;
`Sphere` gains a material and puts it on the record. The render loop in `src/main.rs` follows
scattered rays up to 50 bounces and applies gamma 2 on output. The scene gives the centre sphere a
diffuse material, the ground a diffuse material, and adds a metal sphere.

### A2 - Glass

A `Dielectric` material with a refractive index: Snell's law, total internal reflection, Schlick's
approximation. This branch first carries its half of the shared face-side shape settled in
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`: `HitRecord` gains `front_face`, `Sphere::hit`
makes `normal` face the ray and records the face side from its outward normal, and `Sphere` keeps
its material. Glass reads `front_face` and the ray-facing normal; it adds no field of its own.
Texture coordinates and `HitRecord::new` stay with the geometry plan. The scene gains a glass
sphere.

### A3 - Samples per pixel

`render` takes a sample count; each pixel averages that many rays jittered inside the pixel, sharing
one seeded generator. The default is 16. This is the seam the output plan's command line uses for
`--samples`.

### Z1 - Closing survey and user acceptance

Done; the frozen survey contract is `phases/done/Z1-closing-survey-and-user-acceptance.md`.

### UT - User test

A couple of CLI checks of the program on this branch, run after the closing survey. The user runs
`/user-test`, and the suite is written just before the run. The seed's
`AGENT-INSTRUCTIONS/LOCAL/user-test.json` holds the exact commands and no locks. The phase has no
phase document, advancer or implementer. Each approved non-interactive problem gets a remediation
phase. No shadow session starts.

The first run's merged report is `user-stories/report.md`. Every story command failed at its first
step because the tester shell has no `cargo` on its PATH; the user approved that one problem (P1) as
real and non-interactive, and U1 remediates it. The user test is marked done when U1 is done.

### U1 - User-test command path

**Status:** active.
**Depends on:** none.
**Scope:** make the commands the user test tells the tester to run actually work in the tester's
shell. The repository's gate note already says Cargo lives in `~/.cargo/bin`, and the program itself
builds and renders there; only the test seed's allowlist and the commands quoted in the story steps
use the bare `cargo`, which the shell cannot resolve. Change the seed's `cli` entries and the matching
story commands to `~/.cargo/bin/cargo test`, `~/.cargo/bin/cargo build` and
`~/.cargo/bin/cargo run --release`, keeping the allowlist and the stories identical. No product code,
test, dependency or behaviour changes.
**Expected gate level:** minimal.

**Starting state / reason:**
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` lists `cargo test`, `cargo build` and
  `cargo run --release`; every one exits 127 with "cargo: command not found" in the tester shell.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` already states the toolchain path, so the fix follows an
  existing repository convention rather than adding one.

**Likely areas to touch:**
- `AGENT-INSTRUCTIONS/LOCAL/user-test.json` - the `cli` allowlist.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/user-stories/**/B.md` - the commands the tester is told to run.

**TODOs:**
1. Load the `my-workflow` skill first, because the seed file is workflow material, then point the
   seed's allowlist at the same three commands through the toolchain path already named in the gate
   note.
2. Update the story steps so every quoted command matches the allowlist exactly.
3. Prove each command runs from this worktree under `/bin/sh` and exits 0, including a render whose
   header and pixel count are checked.

**Must not:**
- Change product code, tests, `Cargo.toml`, the requirements or the README.
- Add a second command family, a wrapper script, a PATH export or a new dependency.
- Change the story outcomes; only the command strings move.
- Start another user test or infer the user's acceptance from this phase.
- Use the `question` tool; return `BLOCKED` with the specific issue instead.

**Verification shape:**
- Documentation/configuration gate: reread the changed files, `git diff --check`, and confirm the
  seed still parses as JSON.
- Acceptance: run each allowlisted command once from the worktree under `/bin/sh` and confirm exit 0
  and the rendered header and 20,000 pixel lines. No separate user test is required.

**Exit:** the seed and the stories name the same three runnable commands, and each is proven to work
in the shell the tester uses.
**Move-on gate:** the three commands pass, then the plan orchestrator marks `UT` done.

## Carry-overs

- A2 carries the `front_face` half of the shape both plans share, settled in
  `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`, so glass keeps working after the release merges
  the geometry plan's ray-facing normal.
