## Phase Z1 - Closing survey and user acceptance (done)

**Status:** done.
**Gate level:** minimal.

**Frozen survey result:**
- Surveyed revision `63ac4061765fd93a78133ef78d7f1dc984bfc2b0` on branch `plan-b`; the dated note is
  `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-2026-12-08.md`.
- Method: four independent read-only area scouts in parallel, then one independent cross-check of
  every finding and requirement verdict. No product code, test or permanent doc changed.
- Requirements 7, 8, 9 and 10 hold, each with code and test evidence recorded in the note.
- No defect was found. The findings are low-severity risks and coverage gaps (each shape's own box
  and the triangle's visibility covered by image gates; box exact-contact inclusivity; pre-existing
  dead scaffolding reserved for materials and sampling; two documented preconditions). The
  cross-check corrected one claim and dropped one.
- The rendered scene passes the fixed pixel checks: triangle `(40, 50) == (127, 127, 255)`, centre
  sphere `(100, 50) == (129, 126, 255)`, sky `(0, 0)` blue over red.
- The user accepted the findings and the rendered scene on 2026-12-08; the note's
  `## User acceptance` section records it.

**Guarantees later work relies on:**
- The geometry plan's product outcome is complete on this branch: face side and `(u, v)` on every
  hit, planes and triangles as shapes, a triangle in the fixed scene, and bounding boxes with
  box-before-hit dispatch.
- The release merge still adds the materials field and argument from
  `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A1+plan-b-B2.md`; this branch has no material.
- The `UT` user-test row stays `ready`; the release closes the plan after the user test and any
  remediation.
