# Closing survey: geometry plan

Surveyed revision: `4563d10` on branch `plan-b`. Range: `e180476..4563d10`, seven files, 358
insertions and 10 deletions. The worktree was clean when the survey ran on 2026-12-06. The survey
judged requirements 7 to 10, the plan's binding design rules, the four `done/` contracts, the
release-merge obligation, REPO-RULES §0, §0b and §3a, and the recorded autonomous decisions.

Method: four read-only area scouts ran in parallel (hit record and face side, planes and triangles,
bounding boxes, tests and documentation), then one independent read-only scout cross-checked every
finding, claim by claim, against the code. The orchestrator wrote this note. Nothing was fixed.

## Result against the requirements

- Requirement 7 (the face side and the normal against the ray) holds. `HitRecord::new` is the only
  constructor and sets both (`src/hittable.rs:24-42`). Every shape builds through it.
- Requirement 8 (texture coordinates) holds for spheres (`src/sphere.rs:39-45`), planes
  (`src/plane.rs:45-49`) and triangles (`src/triangle.rs:33,38`).
- Requirement 9 (planes and triangles in the scene) holds. `Plane` and `Triangle` exist with the
  stated constructors, and the fixed scene holds exactly the two spheres and one triangle
  (`src/main.rs:36-46`). The plane is not added to the scene, which the plan did not require.
- Requirement 10 (bounding boxes) holds. Every finite shape reports a box, the plane and the list
  report none, and the list tests the box before the object (`src/hittable.rs:68-77`,
  `src/aabb.rs:19-37`).

The evidence render exited 0 with empty standard error and is a 200 by 100 P3 image with 20000
pixels. The opened PNG shows the normal-coloured sphere over the green ground, the triangle behind
it, and the sky gradient. That matches requirements 7 to 9.

## Findings

### F1 - The release-merge note predates B3 and would drop the bounding boxes (medium, confirmed)

`AGENT-INSTRUCTIONS/PLANS/plan-b/merge-resolution-plan-a-A2-plan-b-B2.md:60-65` and `:91-107` do not
name `src/aabb.rs` or `Hittable::bounding_box`, and the `main.rs` recipe omits `mod aabb` (present at
`src/main.rs:3`). The note directs the merge to change `HittableList::hit` to plan-a's limit
expression, and plan-a's `Hittable` has only `hit` (`../plan-a/src/hittable.rs:54-57`) with no box
test (`../plan-a/src/hittable.rs:71-82`), while this branch has `bounding_box` at
`src/hittable.rs:48-49` and the box-before-object check at `src/hittable.rs:68-77`. Applied
literally, the note would regress B3.

The cross-check confirmed the gap but marked two overstatements. The note does not literally say
"take plan-a's `Hittable`", it says to change the limit expression, and the note's narrow matching
criterion (six-argument constructor, no material module) still passes. The gap is real. The fix
belongs to the merge, not to this phase.

### F2 - One sentence in the merge note is now stale (low, confirmed)

`AGENT-INSTRUCTIONS/PLANS/plan-b/merge-resolution-plan-a-A2-plan-b-B2.md:79` says `src/plane.rs` and
`src/triangle.rs` do not exist. Both exist since B2 `db9e98f`. The next sentence still reads as a
valid instruction. This should be refreshed together with F1. It is frozen B2r text, not a product
defect.

### F3 - Requirement 10 wording is slightly imprecise (low, wording only)

`docs/requirements.md:29-30` says "Every object reports an axis-aligned bounding box" and then "An
infinite plane has no box". The method is `Option<Aabb>` and the plane and list return `None`. The
next sentence and the type resolve the apparent conflict, so this is wording, not a defect. It is
pre-existing and was not changed by plan-b. The cross-check corrected the citation: the "item 10
stays accurate" assertion is in `done/B2-planes-and-triangles.md:29-30`, not the B3 render bullet.

### F4 - The shared repository map misses the glass material (low, out of plan-b scope)

`AGENT-INSTRUCTIONS/LOCAL/project.md:5` describes `material.rs` as the trait plus diffuse and metal,
but plan-a adds `Dielectric` (`../plan-a/src/material.rs:61`). `src/material.rs` does not exist in
this worktree and the merge note defers the map update to the release merge. This is plan-a and
release work, not a plan-b defect.

### F5 - A pre-existing style point (informational, not confirmed as written)

`docs/requirements.md:3-4` is three sentences, not two as the area scout claimed, and the one
sentence rule is written for published pages. Pre-existing and outside plan-b.

### F6 - The README code fence language (informational, out of scope)

`README.md:5` uses the `sh` fence tag, which is not in the style guide's illustrative list. The
README is user reviewed and was not changed by plan-b. Cosmetic.

## Claimed issues that are not defects

- A ray exactly tangent to a surface (`dot == 0`) makes `front_face` false and stores a
  perpendicular normal (`src/hittable.rs:27-32`). It is the frozen formula, measure-zero and not
  reachable in the fixed scene.
- `acos(-n.y)` can return NaN at an exact pole (`src/sphere.rs:41`). Not reachable in the scene and
  prescribed by the contract.
- `HitRecord::new`'s doc comment omits `u` and `v` (`src/hittable.rs:25`). Cosmetic.
- The unused `#[allow(dead_code)] mod rng;` (`src/main.rs:9-10`). The rng module belongs to the
  materials and sampling work and is expected to be unused mid-plan.
- No test covers `bounding_box() == None` or a tightening limit. B3 specified exactly three tests and
  the branches are trivial, so this is optional coverage, not a defect.
- The box test is inclusive at the near limit while shape hits reject `t >= t_max`. It can only
  cause a harmless non-cull at an exact limit, never a wrong hit.

## Complexity, duplication, dead code and records

No unnecessary complexity, duplication or dead code was found in the product code. `HitRecord::new`
is the one constructor, each shape has one intersection path, and the box test is one slab loop. No
retained record, hash, receipt, byte map, snapshot or parametrization matrix exists. The only
`#[allow(dead_code)]` attributes are the four frozen record fields and the rng module. The record
fields have no production reader on this branch, which the B1 contract makes deliberate, and the
release merge gives them readers through the material loop and later plans.

## Test budget

13 test functions exist. Plan-b added 8 (B1 2, B2 3, B3 3), adapted one sphere test for `front_face`,
and deleted none. Every phase stayed at or under the three-function cap. No test targets a private
helper, exact wording or an exact body, and no test asserts a fixture's own output. There is no
quota-driven packing. The `src/rng.rs` test is unchanged.

## Documentation

`README.md` and `docs/requirements.md` were not changed by plan-b and remain accurate apart from the
F3 wording nit. The repository map names `aabb.rs`, `plane.rs` and `triangle.rs`. Comments and test
names never mention a plan. The release-merge note's target code block is byte-identical to the
shared design, but the note as a whole needs the F1 and F2 refresh before the release applies it.

## Drift from decisions and the release obligation

The branch matches the recorded autonomous decisions. It carries no material module, and the merge
note records the material dimension and the triangle's `Lambertian` material for the release. The one
drift is F1, the merge note not covering B3. No other binding design rule is broken.

## User-review list

- F1 and F2: refresh the release-merge note so it keeps `src/aabb.rs`, `Hittable::bounding_box` and
  the box-before-object check, and drops the now-false sentence about the plane and triangle files.
  This is merge work, not a plan-b code defect.
- F3: decide whether to tighten requirement 10's wording. Pre-existing and user owned.
- F4: the shared repository map needs `Dielectric` once plan-a's glass lands.
