## Phase B2r - Release merge delta

**Status:** done.
**Gate level:** minimal.
**Frozen at:** note commit `6b86901` in the workspace root; product branch `plan-b` unchanged at
`ada7172`.

**Frozen contract:**
- `AGENT-INSTRUCTIONS/PLANS/plan-b/merge-resolution-plan-a-A2-plan-b-B2.md` records the release-merge
  delta for pair `plan-a-A2+plan-b-B2`: plan-b's pre-merge contract, the target shared `HitRecord` and
  seven-argument `HitRecord::new`, and the per-file merge edits for `src/hittable.rs`,
  `src/sphere.rs`, `src/plane.rs`, `src/triangle.rs`, `src/vec3.rs`, `src/main.rs` and
  `AGENT-INSTRUCTIONS/LOCAL/project.md`.
- The note's target code block is byte-identical to
  `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`; every existing path and signature in it
  matches this worktree and `../plan-a/src/`, and `src/plane.rs` and `src/triangle.rs` are labelled as
  B2's future files.
- plan-b stays material-free until the release merge: six-argument `HitRecord::new`, no `Material`
  module, `HitRecord` and `Sphere` untouched, and B2's `Plane` and `Triangle` built against that same
  six-argument record.
- No product, test, configuration or documentation file changed. Test budget: 0 added, 0 changed,
  0 deleted.
