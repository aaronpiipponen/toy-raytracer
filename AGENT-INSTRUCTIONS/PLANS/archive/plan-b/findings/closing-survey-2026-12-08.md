# Closing survey - Geometry plan (plan-b)

- **Date:** 2026-12-08
- **Revision surveyed:** `63ac4061765fd93a78133ef78d7f1dc984bfc2b0`, branch `plan-b`, clean tree.
- **Scope:** everything this plan added or changed - the hit record's face side and texture
  coordinates (`src/hittable.rs`), `Plane` and `Triangle` (`src/plane.rs`, `src/triangle.rs`),
  `Aabb` and box-before-hit dispatch (`src/aabb.rs`, `src/hittable.rs`), the scene and module
  wiring (`src/main.rs`), vector math (`src/vec3.rs`), the 13 tests, and the permanent docs
  (`docs/requirements.md`, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/project.md`).
- **Method:** four independent read-only area scouts ran in parallel over the whole of their area
  (record and dispatch, shapes, scene and vector math, tests and docs). One further independent
  read-only scout then re-opened the cited evidence for every finding and every requirement verdict
  and labelled each one. Only confirmed or corrected findings appear below; the one unsupported
  claim was dropped (it is named in the complexity section for completeness).

## Requirement verdicts

| Requirement | Verdict | Evidence |
|---|---|---|
| 7 - every hit records the front face and the normal always points against the ray | holds | `src/hittable.rs:27-32` derives `front_face` and turns the normal; `src/sphere.rs:58-80` asserts a front-face and a back-face hit |
| 8 - every hit records `(u, v)` in 0..=1 by the three formulas | holds | sphere `src/sphere.rs:41-44` (test `0.25, 0.5`), plane `src/plane.rs:31-40` (test `0.5, 0.75`), triangle `src/triangle.rs:26-47` (test `0.25, 0.5`) |
| 9 - the scene can hold infinite planes and triangles | holds | `src/plane.rs`, `src/triangle.rs`, and the triangle in `src/main.rs:42-46`; the fixed scene holds no plane, as the phase contract fixes |
| 10 - every object reports a box, the list tests it before the object, a plane has none and is always tested | holds | `src/aabb.rs`, the four `bounding_box` impls (`src/hittable.rs:81`, `src/sphere.rs:48`, `src/plane.rs:44`, `src/triangle.rs:53`), box test at `src/hittable.rs:69-74`, tests at `src/hittable.rs:112-133` |

## Findings

Every finding below carries its cross-check label. None is a defect in the shipped behavior.

### Area 1 - record and scene dispatch

1. **`src/hittable.rs:11-21,33` - CONFIRMED, risk.** All `HitRecord` fields are `pub`, so
   "`HitRecord::new` is the only constructor" is a convention, not an enforcement. All three shapes
   call the constructor and the only struct literal is inside it, so there is no present defect.
2. **`src/aabb.rs:40` with `src/sphere.rs:33-35`, `src/triangle.rs:45`, `src/plane.rs:27` -
   CONFIRMED, risk.** The slab test accepts exact contact at `t == t_max` while every shape rejects
   `t >= t_max`. A box touched exactly at the running limit can cause one extra `object.hit` call;
   its result is then rejected, so the rendered image cannot change.
3. **`src/aabb.rs:8-9` and `src/hittable.rs:55` - CONFIRMED, minor complexity.** `Aabb.min`/`max`
   and `HittableList.objects` are public but have no reader outside their defining modules.
4. **`src/hittable.rs:13-21` - CONFIRMED, risk by design.** `point`, `front_face`, `u` and `v`
   carry `#[allow(dead_code)]`: requirements 7 and 8 and the B1 contract require them, and only
   `normal` is read in product code today.

### Area 2 - shapes

5. **`src/sphere.rs:41` - CONFIRMED, low risk.** `acos(-outward_normal.y)` is not clamped and the
   outward normal is a division rather than a normalization, so a pole hit with unlucky rounding
   could give a NaN `v`. `(u, v)` are unread in product code, so there is no visible effect.
6. **`src/triangle.rs:9,30` - CONFIRMED, low risk.** `PARALLEL_EPSILON = 1e-9` is absolute, so a
   triangle whose edges are far below 1 unit would be rejected for every ray. The scene triangle
   spans 0.8 units, so it is unaffected.
7. **`src/plane.rs:8,15-18` - CORRECTED.** The doc says the normal must be nonzero and `new` does
   not check it, but a zero normal is caught at `src/plane.rs:23` (`denominator == 0.0` returns
   `None`), so it cannot produce NaN. The precondition gap exists; the original NaN judgment does
   not.
8. **`src/sphere.rs:16-18,49-50` - CONFIRMED, unrealistic-input risk.** A negative radius would
   reverse the box and point normals inward; the scene uses positive radii only.

### Area 3 - scene and vector math

9. **`src/vec3.rs:66-71` - CONFIRMED, pre-existing dead code.** The elementwise `Mul<Vec3>` has no
   call site on this branch. It predates the plan and implements an external trait, so no lint
   fires.
10. **`src/main.rs:10-12` - CONFIRMED, pre-existing stale comment.** `mod rng` is unused in product
    code and its comment says "scattering and sampling", which this branch does not do. It belongs
    to the materials and sampling work.
11. **`src/main.rs:6-8` - CONFIRMED, contract-sanctioned.** The module-wide `#[allow(dead_code)]` on
    `mod plane` is broader than its one-line justification, but the B2r contract explicitly requires
    that allowance because the fixed scene holds no plane.

### Area 4 - tests and docs

12. **`src/sphere.rs:48-51`, `src/triangle.rs:53-65` - CONFIRMED, coverage gap.** No test asserts
    either shape's own `bounding_box`; only `Aabb::hit` and the `Plane`/`MissedBox` boxes are
    exercised.
13. **`src/main.rs:97-108` - CONFIRMED, coverage gap.** No `cargo test` places the triangle in a
    list or checks a triangle pixel, so the triangle's box-gated visibility is protected only by the
    B2r image gate and this survey's render.
14. **`AGENT-INSTRUCTIONS/LOCAL/project.md:5` - CONFIRMED, expected.** The map names `material.rs`,
    which is plan-a's module and absent from this worktree. The file is shared across worktrees and
    the release merges the plans, so this is expected cross-plan state.
15. **`src/sphere.rs:71-80` - CONFIRMED, minor coverage gap.** B1 states that a surface point gets
    the same `(u, v)` from outside or inside, but the inside test asserts only `t`, `front_face` and
    the normal.
16. **`src/rng.rs:29-36` - CONFIRMED, defensible.** The RNG-sequence test is not in the workspace's
    listed test exceptions, but it predates the plan, is small, and supports the reproducibility
    invariant.

## Complexity, duplication, dead code, test bloat, stale docs, drift

- **Duplication:** none found. Colour arithmetic appears once in `ray_colour`; cross, dot and unit
  are centralized in `src/vec3.rs`; no second nearest-record path or second box implementation.
- **Dead code:** only the pre-existing elementwise `Mul<Vec3>` (finding 9) and the rng module and
  its stale comment (finding 10), both reserved for later plans. The one unsupported cross-check
  claim was that `Neg for Vec3` is unused; it is used at `src/hittable.rs:31` and was dropped.
- **Complexity:** the public `Aabb` fields and `HittableList.objects` (finding 3) and the
  contract-sanctioned module-wide plane allowance (finding 11). No cached boxes, hierarchy, mutable
  state, epsilon around the box, or defensive branch.
- **Test bloat:** none. Every test proves required behavior, the `MissedBox` double is a six-line
  call spy that re-implements nothing, and each phase stayed within the three-new-test cap.
- **Stale docs:** the `rng` comment (finding 10); `docs/requirements.md` items 7 to 10 and
  `README.md` are accurate for this branch; the repository map's sibling entry is expected
  (finding 14).
- **Drift from the user's decisions:** none. The release-scope triangle material `(0.2, 0.4, 0.8)`
  is recorded in `autonomous-decisions.md` and correctly absent from this branch; it is not drift.

## Out-of-scope observations

- `docs/requirements.md:29-30` says "Every object reports an axis-aligned bounding box", but
  `HittableList::bounding_box` returns `None` (`src/hittable.rs:81-83`) as the B3 contract intends.
  No nested list exists, so the broader wording is not exercised.
- Requirements items 1 to 6 and 11 to 14 describe materials, sampling, PNG and the command line,
  which belong to the materials and output plans and are absent here by design.
- `src/rng.rs` and `HitRecord.point` are scaffolding for the materials plan; they are dead on this
  branch by design.
- The `Aabb` parallel test uses exact `direction == 0.0`; the no-epsilon choice is frozen by B3.
  Traced for rays starting outside, inside and on the boundary, the boolean is correct.

## Render evidence

Acceptance render of the final scene on the surveyed revision:

- Command: `~/.cargo/bin/cargo build --release` then `./target/release/toy-raytracer > /tmp/opencode/closing-survey.ppm`; exit status 0.
- File header: `P3`, `200 100`, `255` (the fixed 200 by 100 PPM on standard output; this branch has no command line).
- Pixel checks passed: `(40, 50) == (127, 127, 255)` (triangle), `(100, 50) == (129, 126, 255)` (centre sphere), `(0, 0)` has `blue > red` (sky).
- The image shows the normal-coloured scene: the blue triangle left of centre, the centre sphere and the large ground sphere over the sky gradient.

## User-review list

Nothing here is a defect; each is a risk or a deliberate tradeoff for the user to accept or send to
remediation.

1. **Coverage gaps (findings 12, 13, 15).** Each shape's own box and the triangle's rendered
   visibility have no unit test; the inside/outside `(u, v)` guarantee is unpinned. The geometry is
   simple and the image gates plus this render cover the visible behavior. Recommendation: accept.
   Adding tests would exceed the phases' test budgets without user approval.
2. **Box contact inclusivity (finding 2).** Exact contact can cause one redundant `hit` call with no
   change to the image. Recommendation: accept; the simple no-epsilon slab test is deliberate.
3. **Pre-existing dead helpers and the rng comment (findings 9, 10, 16).** They belong to the
   materials and sampling work and are resolved there. Recommendation: accept.
4. **Precondition gaps (findings 7, 8).** A zero plane normal is safely rejected; a negative sphere
   radius is not used. Recommendation: accept; documenting a precondition is proportional here.
5. **Public-field and module-allowance breadth (findings 3, 11).** Minor API surface; the allowance
   is contract-mandated. Recommendation: accept.

## User acceptance

- **Date:** 2026-12-08
- **Verdict:** accepted. The user accepted the survey findings and the rendered scene at `/tmp/opencode/closing-survey.ppm` and asked to continue with the plan.
