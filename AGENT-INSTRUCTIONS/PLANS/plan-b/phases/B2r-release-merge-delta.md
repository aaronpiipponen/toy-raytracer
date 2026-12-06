## Phase B2r - Release merge delta

**Status:** active.
**Depends on:** B1 (`done/B1-face-side-and-texture-coordinates.md`) and the settled design
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`.
**Scope:** write one plan note, `AGENT-INSTRUCTIONS/PLANS/plan-b/merge-resolution-plan-a-A2-plan-b-B2.md`,
that records exactly how the release merge combines plan-b's face-side hit record and shapes with
plan-a's material dimension. The phase changes no product code, adds no `Material` type or material
module, and copies nothing from plan-a. B2 stays on plan-b's branch contract: the six-argument
`HitRecord::new(ray, t, point, outward_normal, u, v)`, with no material, and `HitRecord` and `Sphere`
untouched on this branch.
**Gate level:** minimal - the phase writes one plan document and changes no product, test,
configuration or documentation file. The changed-file reread and the shared-design cross-check are the
whole gate.
**Simplicity statement:** one note is the only artifact. It records the merge recipe and the target
code; it does not add a material module, a second hit record, a second constructor, a merge script or a
test. It records no optional branch, no compatibility layer and no fallback shape. The geometry
branch's code stays material-free until the release merge.

**Current state (verified):**
- `src/hittable.rs:6-21` - `#[derive(Clone, Copy, Debug)] pub struct HitRecord { pub t: f64, pub point:
  Vec3, pub normal: Vec3, pub front_face: bool, pub u: f64, pub v: f64 }`; the normal faces against the
  ray and `front_face` records the side.
- `src/hittable.rs:23-41` - `pub fn new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64,
  v: f64) -> Self`; six arguments, no material, the only constructor.
- `src/hittable.rs:60-71` - `HittableList::hit` reads the nearest distance with
  `nearest.map_or(t_max, |hit| hit.t)`, which relies on `HitRecord: Copy`.
- `src/sphere.rs:9-18` - `pub struct Sphere { pub center: Vec3, pub radius: f64 }` and
  `pub fn new(center, radius) -> Self`; no material field.
- `src/sphere.rs:20-46` - `Sphere::hit` derives latitude/longitude (u, v) and calls the six-argument
  `HitRecord::new`.
- `src/main.rs:3-10` - module list has no `material` module and no `plane` or `triangle` yet;
  `src/main.rs:32-37` - `scene()` holds two spheres and normal colouring.
- `src/vec3.rs:21-29` - `cross` still carries `// For the triangle normals the geometry plan adds.`
  and `#[allow(dead_code)]`; B2 removes both.
- `phases/B2-planes-and-triangles.md` - the held B2 draft, to be re-detailed after this phase; it
  plans `Plane` and `Triangle` against the six-argument constructor and deliberately adds no material.
- `../plan-a/src/material.rs:1-137` - plan-a's `Material` trait, `Lambertian`, `Metal` and their tests;
  the only material implementation in either worktree.
- `../plan-a/src/hittable.rs:9-16` - plan-a's `HitRecord` with `t`, `point`, `normal` and `material:
  Rc<dyn Material>`, no `Copy`; `../plan-a/src/hittable.rs:35-45` - its `HittableList::hit` uses
  `nearest.as_ref().map_or(t_max, |hit| hit.t)`.
- `../plan-a/src/sphere.rs:10-52` - plan-a's `Sphere` with the material field and a direct record
  literal; `../plan-a/src/main.rs:54-72` - the three A1 spheres and their materials.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` - the settled target code and the division
  of work between the two plans.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` - the target shared code and the rule that
  plan-b adds no material.
- `src/hittable.rs`, `src/sphere.rs`, `src/main.rs`, `src/vec3.rs` - the current plan-b contract the
  note names.
- `../plan-a/src/material.rs`, `../plan-a/src/hittable.rs`, `../plan-a/src/sphere.rs`,
  `../plan-a/src/main.rs` - plan-a's side of the merge; read them in the sibling worktree.
- `phases/B2-planes-and-triangles.md` - the shape work B2 will do against the six-argument constructor.
- `docs/requirements.md` items 1 to 10 - the merged behaviour the note preserves.
- `AGENT-INSTRUCTIONS/BUILDING/RELEASE-WORKFLOW.md` step 8 - the release merge and gate that consume
  this note.
- `AGENT-INSTRUCTIONS/BUILDING/DOCUMENTATION-STYLE-GUIDE.md` - prose rules for the note.

**Build plan:**
1. Create `AGENT-INSTRUCTIONS/PLANS/plan-b/merge-resolution-plan-a-A2-plan-b-B2.md` with the title
   `# Release merge delta: plan-a A2 + plan-b B2` and a first line naming the pair
   `plan-a-A2+plan-b-B2`, the leader `plan-b`, and the shared design
   `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`.
2. The note's first section, `## plan-b before the merge`, states the current branch contract exactly:
   six-argument `HitRecord::new`, `front_face`, `u`, `v`, no material, `HitRecord` derives `Copy` and
   `HittableList::hit` uses `map_or`; `Sphere::new(center, radius)`; B2's `Plane` and `Triangle` take
   six-argument records and no material.
3. The note's `## Target shared code` section holds this exact block:

   ```rust
   pub struct HitRecord {
       pub t: f64,
       pub point: Vec3,
       pub normal: Vec3,        // always against the incoming ray
       pub front_face: bool,    // true when the ray met the outside
       pub u: f64,
       pub v: f64,
       pub material: Rc<dyn Material>,
   }

   impl HitRecord {
       pub fn new(
           ray: &Ray,
           t: f64,
           point: Vec3,
           outward_normal: Vec3,
           u: f64,
           v: f64,
           material: Rc<dyn Material>,
       ) -> Self;
   }
   ```

   and states: `HitRecord` does not derive `Copy` (it holds an `Rc`); `HitRecord::new` computes
   `front_face = ray.direction.dot(outward_normal) < 0.0`, flips the normal for a back-face hit, is the
   only constructor, and every shape builds through it. Keep this code identical to the shared design.
4. The note's `## Merge edits` section lists each file and the exact result:
   - `src/hittable.rs` - take plan-a's `use std::rc::Rc;` and `use crate::material::Material;`, the
     material field and the material doc, add B1's `front_face`, `u` and `v` fields, and write the
     seven-argument constructor above. Remove every derive. Change `HittableList::hit` to plan-a's
     `nearest.as_ref().map_or(t_max, |hit| hit.t)`.
   - `src/sphere.rs` - one `Sphere` with `pub center: Vec3`, `pub radius: f64`, `pub material:
     Rc<dyn Material>` and `pub fn new(center, radius, material)`; `hit` keeps B1's latitude/longitude
     (u, v) and ends `Some(HitRecord::new(ray, t, point, outward_normal, u, v,
     Rc::clone(&self.material)))`.
   - `src/plane.rs` and `src/triangle.rs` - B2 creates these files after this phase, so they do not
     exist here yet; the note names them as B2's future files. At merge, add `use std::rc::Rc;` and
     `use crate::material::Material;` beside B2's existing `hittable`, `ray` and `vec3` imports, add
     `pub material: Rc<dyn Material>` to each type, take `material` as the last argument of `new`, and
     pass `u`, `v` and `Rc::clone(&self.material)` to `HitRecord::new`. Their tests import
     `crate::material::Lambertian`, `crate::vec3::Colour` and `std::rc::Rc`, pass a
     `Rc<dyn Material>` (a `Lambertian`) to `new`, and keep their `front_face` and (u, v) assertions.
   - `src/vec3.rs` - keep B2's removal of the plan comment and the `#[allow(dead_code)]` above
     `cross`.
   - `src/main.rs` - use plan-a's `src/main.rs` as the base: keep `use std::rc::Rc;`,
     `use material::{Lambertian, Metal};`, `use rng::Rng;`, `SEED`, `MAX_BOUNCES`, `ray_colour`,
     `sky_colour`, `render`, `to_byte`, `write_ppm` and the test module. Delete plan-b's
     `the_center_pixel_shows_the_sphere_facing_the_camera`, which asserts the normal colouring that the
     material loop replaces; keep only `the_top_row_is_sky`. Add `mod plane;` with its
     `#[allow(dead_code)]` when the scene still has no plane, `mod triangle;`, and
     `use triangle::Triangle;`. Add B2's triangle to `scene()` with a `Lambertian`:
     ```rust
     world.add(Box::new(Triangle::new(
         Vec3::new(-1.6, 0.2, -2.0),
         Vec3::new(1.6, 0.2, -2.0),
         Vec3::new(0.0, 1.6, -2.0),
         Rc::new(Lambertian::new(Colour::new(0.2, 0.6, 0.3))),
     )));
     ```
   - `AGENT-INSTRUCTIONS/LOCAL/project.md` - the repository map names both plans' modules: `material.rs`
     with the `Material` trait and its implementors, `plane.rs` and `triangle.rs`.
5. The note's `## After the merge` section states: run `cargo build`, `cargo test`,
   `cargo clippy -- -D warnings`, `cargo fmt --check` and `git diff --check`, run the rendered-image
   gate (the scene shows the three spheres, the triangle and the sky), and confirm by grep that
   `HitRecord {` appears only inside `HitRecord::new`.
6. The note's `## Must not` section states: no material module or material code from plan-b; no second
   hit record, constructor or face flag; no change to plan-b's branch code in this phase; B2 keeps the
   six-argument constructor until the merge; no plan-a file is copied into plan-b.
7. Cross-check every path and signature in the note that exists today against `src/` in this worktree
   and `../plan-a/src/`. The `src/plane.rs` and `src/triangle.rs` edits are B2's future files: check
   their types and constructors against the shared design and B2's contract, not against the current
   tree, and keep them labelled as B2's files. Fix the note, not the code, on a mismatch.

**Callers / wiring to update:**
- `AGENT-INSTRUCTIONS/PLANS/plan-b/merge-resolution-plan-a-A2-plan-b-B2.md` - created; the only
  artifact.
- `src/hittable.rs`, `src/sphere.rs`, `src/main.rs`, `src/vec3.rs` - read only; no edit in this phase.
- `../plan-a/src/material.rs`, `../plan-a/src/hittable.rs`, `../plan-a/src/sphere.rs`,
  `../plan-a/src/main.rs` - read only; no edit from this worktree.
- No product caller, module list or test changes.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; the note is plan material, not product state.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-b/merge-resolution-plan-a-A2-plan-b-B2.md` - created: the release merge delta, target shared code and per-file merge edits.
- Adds: nothing (no product file, dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Change no product code, test, configuration or documentation file; the only write is the plan note.
- Do not add `src/material.rs` or any `Material` type to plan-b, do not import plan-a's module, and do
  not copy plan-a's code into this worktree.
- Do not edit `HitRecord`, `HitRecord::new` or `Sphere` on plan-b's branch; B2 stays on the
  six-argument contract until the release merge.
- Do not change the shared design file, another plan's files or the held B2 phase file.
- The note states present code and the merge result, not history or review narration, and its code
  blocks match the shared design exactly.
- No dependency in `Cargo.toml`, no `unsafe`, single-threaded (domain invariants 1 and 3).

**Tests:**
- New/changed/deleted: none; the phase adds and changes no test function (REPO-RULES §3a).
- Fast gate: documentation-only, so the changed-file reread plus `git diff --check` in the workspace
  root; no `cargo` command is required because no product file changes.
- Conditional gates: none; no render loop, material, camera or output seam changes on this branch.
- Slow gate (>2 minutes): none.

**User test (acceptance):**
- **Executor:** not required.
- Not required - the changed-file reread and the cross-check against both worktrees prove acceptance;
  there is no runtime behaviour to observe.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `merge-resolution-plan-a-A2-plan-b-B2.md` exists and names the pair, the leader, the shared
  design and plan-b's pre-merge contract.
- [ ] Its target `HitRecord` and seven-argument `HitRecord::new` match the shared design exactly,
  including the no-`Copy` rule and the ray-facing normal.
- [ ] Every per-file merge edit names a real current file and symbol from this worktree or
  `../plan-a/src/`, except the `src/plane.rs` and `src/triangle.rs` edits, which are labelled as B2's
  future files and match the shared design's target; the `src/main.rs` edit names the surviving test
  and the kept plan-a imports, constants and helpers; the triangle scene literal uses the
  `Lambertian` and albedo stated above.
- [ ] The note's must-not list keeps the material dimension off plan-b's branch until the merge.
- [ ] No product, test, configuration or documentation file changed; `git status` in the plan-b
  worktree shows no product edit from this phase.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 0 added, 0 changed, 0 deleted test
  functions.
- [ ] Safety commit: none needed on branch `plan-b`, because no product file changes; the plan note is
  committed with the workspace root by the workflow.
- [ ] Revision-bound verification receipt exists, or an honest documentation-only receipt naming the
  base revision and the unchanged tested head; separate user acceptance was not required.
- [ ] On passing evidence: compress this file into `done/B2r-release-merge-delta.md` (frozen contract
  only) and flip the `full-plan.md` status row to `done`.
- [ ] `REVIEW AND ADVANCE` continues in the same session: promote B2 and re-detail it from current code
  against the six-argument contract, unless a user gate or the end of the plan stops it.

**Exit:** the plan folder holds one note that states the exact release-merge delta, every signature in
it matches the plan-b and plan-a worktrees, and plan-b's branch code and tests are unchanged.
