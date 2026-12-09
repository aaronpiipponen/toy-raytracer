# Geometry Plan

> **Status:** scoped forward plan on branch `plan-b`.
> **Scope:** what a hit records and which shapes exist: the front-face flag, texture coordinates,
> planes, triangles and bounding boxes (`docs/requirements.md` items 7 to 10).
> **Out of scope:** materials and scattering (the materials plan); the PNG writer, the command line
> and progress output (the output plan).
> **Target:** a correct, small hobby raytracer.
>
> **How to use this plan:** expand exactly one phase into an implementation-grade phase from
> current code before coding. The user-test phase is never detailed.

## Phase status

| Phase | Title | Status | Gate level | Depends on | Phase file | Exit state | Move-on gate |
|---|---|---|---|---|---|---|---|
| B1 | Face side and texture coordinates | done | standard | - | `phases/done/B1-face-side-and-texture-coordinates.md` | every hit records its face side and (u, v) | gates green |
| B2 | Planes and triangles | not applicable | standard | B1 | - | superseded by B2r | none (superseded by B2r) |
| B2r | Planes and triangles under the shared hit-record design | done | standard | B1 | `phases/done/B2r-planes-and-triangles.md` | the scene can hold planes and triangles | gates green, rendered image shows a triangle |
| B3 | Bounding boxes | done | standard | B2r | `phases/done/B3-bounding-boxes.md` | the scene list skips objects whose box the ray misses | gates green, same image as before |
| Z1 | Closing survey and user acceptance | done | minimal | B1 + B2r + B3 | `phases/done/Z1-closing-survey-and-user-acceptance.md` | the user accepts the result | the user accepts |
| UT | User test | done | - | - | - | the user ran /user-test and its approved CLI problems have one remediation phase | the user approves the merged report and its remediation is done |
| R1 | User-test remediation: verifiable render evidence | done | standard | - | `phases/done/R1-user-test-remediation-verifiable-render-evidence.md` | the render story's evidence is checkable without reading the full stdout | fast gate green, image byte-identical; then UT is marked done |

## How to implement this plan

Read `docs/requirements.md` and the code a phase touches before detailing it. Never invent a name.
Commit whenever useful. Run the fast gate in `AGENT-INSTRUCTIONS/LOCAL/gates.md`.

## Binding design rules

- `HitRecord` in `src/hittable.rs` stays the one record every shape returns. A helper on it sets
  the normal against the ray and records the face side, so every shape does it the same way.
- One module per shape in `src/`.

## Starting state

`HitRecord` in `src/hittable.rs` holds `t`, `point` and the outward `normal`; `Sphere` in
`src/sphere.rs` builds it. `HittableList` tests every object. `Vec3::cross` exists and is unused.

## Scoped phases

### B1 - Face side and texture coordinates

`HitRecord` gains `front_face` and `u`, `v`. A helper sets the normal against the ray from the
outward normal. `Sphere` fills (u, v) from latitude and longitude. The normal-colouring in
`src/main.rs` keeps working.

### B2 - Planes and triangles (not applicable)

Superseded by B2r under the settled shared hit-record contract
(`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A1+plan-b-B2.md`). No work runs in this row.

### B2r - Planes and triangles under the shared hit-record design

`src/plane.rs` (a point and a normal; (u, v) from the hit position along two in-plane axes, modulo
1) and `src/triangle.rs` (three vertices, Möller-Trumbore; (u, v) barycentric). Both shapes build
records through this branch's six-argument `HitRecord::new` and carry no material; `scene()` adds a
triangle with no material argument. The release merge adds the material field and argument from the
shared design; this branch must compile and pass its gates alone and never import another plan's
module.

### B3 - Bounding boxes

An `Aabb` type, a `bounding_box` method on `Hittable` returning `Option<Aabb>` (none for a plane),
and `HittableList` testing a box before its object.

### Z1 - Closing survey and user acceptance

The binding closing survey of everything the plan added or changed: one read-only `ops-scout` per
area in parallel, then one independent `ops-scout` cross-checking every finding against the code, and
the orchestrator writes the dated note in `findings/`. Findings go to the user; none are fixed in
this phase. Also render the scene, compare it with the requirements, and ask the user to accept.

### UT - User test

A couple of CLI checks of the program on this branch, run after the closing survey. The user runs
`/user-test`, and the suite is written just before the run. The seed's
`AGENT-INSTRUCTIONS/LOCAL/user-test.json` holds the exact commands and no locks. The phase has no
phase document, advancer or implementer. The report's approved non-interactive problems get one
remediation phase. No shadow session starts.

### R1 - User-test remediation: verifiable render evidence

**Status:** active. **Depends on:** Z1 (accepted closing survey) and the user test report
`user-stories/report.md`.

**Scope:** fix the two approved non-interactive user-test problems with one remediation phase. Both
are real and agent-executable; no shadow session runs and the user test is not rerun. The product's
output stays byte-identical. No command line, file-output option, PNG or progress output is added:
the output plan owns those and this branch must not duplicate them.

**Starting state / reason:**
- P1: the tester tool truncates the release run's standard output after about 1,100 of the 20,000
  pixel lines, so a tester cannot observe the triangle, the ground sphere or the total line count.
  The program's output is correct; the tester's own suggested remedy is a scene-level assertion so
  `cargo test` covers the triangle instead of reading the whole stream.
- P2: the story asks for a before/after comparison but supplies no reference. The B3 phase already
  proved the image byte-identical at implementation time; the story needs an observable reference
  instead of an impossible one.
- The user approved both problems as real and non-interactive.

**TODOs:**
1. Add one scene-level test that casts the camera ray for the story's triangle pixel through
   `scene()` and asserts the hit is the triangle (its point on the `z = -1` plane and its normal
   `(0, 0, 1)` directed against the ray), proving the triangle is in the scene and not skipped by
   the bounding-box dispatch. Keep it independent of rendered colours and materials.
2. Add one output-completeness test that writes the rendered pixels through `write_ppm` into a
   buffer and asserts the header (`P3`, `WIDTH HEIGHT`, `255`), exactly `3 + WIDTH * HEIGHT` lines,
   and that every pixel line holds three whole numbers in 0..=255.
3. Rewrite the render story's `A.md` and `B.md`: verify the header and the visible first sky rows
   from the run, and use the two automated checks as the evidence for the triangle and the complete
   image; remove the unobservable whole-image/line-count inspection and the before/after comparison
   with no reference, and name the pinned expectations as the reference.
4. Run the fast gate and the rendered-image conditional gate; the image must stay byte-identical.

**Must not:**
- Do not change the render output, `render`, `ray_colour`, `to_byte`, the scene, the PPM format or
  the camera; no command line, file output, PNG, progress line or dependency.
- Do not pin rendered pixel colours in the new tests: the materials plan changes the colours at the
  release merge. Assert geometry and output shape only.
- Do not add more than the two new test functions, and do not delete or weaken an existing test.
- Do not rerun the user test, start a shadow session, or alter another plan's files.
- Do not name test functions from the story or add plan/phase references to code comments.

**Verification shape:**
- Fast gate: `cargo test` (named tests), then `cargo build`, `cargo clippy -- -D warnings`,
  `cargo fmt --check`, `git diff --check`.
- Rendered-image conditional gate: base PPM before editing and post PPM after, `cmp` identical.
- Story reread: every step is observable by a tester with the three allowed commands, and the
  reference is stated.
- No user rerun; no slow gate.

**Exit:** the triangle and the complete-output claims are proven by `cargo test`, the corrected
story asks only for observable checks, and the image is unchanged.

**Move-on gate:** fast gate and image gate green; then the `UT` row is marked `done` because the
report is approved and its approved non-interactive problems are remediated.

## Carry-overs

None.
