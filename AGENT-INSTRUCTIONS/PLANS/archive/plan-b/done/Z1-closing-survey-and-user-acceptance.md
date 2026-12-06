## Phase Z1 - Closing survey and user acceptance

**Status:** done.
**Gate level:** minimal.
**Frozen at:** commit `4563d10` on branch `plan-b`.
**Survey note:** `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-2026-12-06.md`.
**Evidence render:** `/tmp/opencode/plan-b-survey.png` (not retained).

**Frozen contract:**
- The closing survey ran at `4563d10` with four read-only area scouts and one independent
  cross-check. Requirements 7 to 10 hold and no product, test or permanent-doc defect was found.
- The user accepted the survey findings and the rendered result on 2026-12-06, with the
  recommendation that the release-merge note be refreshed.
- Carried into the release: the release-merge note
  `merge-resolution-plan-a-A2-plan-b-B2.md` predates B3 and, applied literally, would drop
  `src/aabb.rs` and `Hittable::bounding_box`. The merge must keep the box-before-object traversal,
  the `mod aabb;` declaration and the six-argument record contract while adding the material
  dimension from the shared design. Its stale sentence that `src/plane.rs` and `src/triangle.rs` do
  not exist must go.
- Test budget: 0 added, 0 changed, 0 deleted.
- The plan is ready for its release and is not archived here. Closure belongs to the release.
