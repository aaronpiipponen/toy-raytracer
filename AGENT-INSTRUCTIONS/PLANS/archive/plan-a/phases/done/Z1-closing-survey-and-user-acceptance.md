## Phase Z1 - Closing survey and user acceptance [DONE]

Implemented and verified. Build instructions retired. Later phases consume these frozen contracts:

- `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/materials-survey-2026-12-08.md` is the plan's closing
  survey note at revision `d4648c7`; the user accepted its findings and the rendered image on
  2026-12-08, with the recommendation to leave the findings unfixed.
- The survey found no product defect. The accepted low-severity items are the metal absorption test's
  unrepresentative hit record, the glass doc sentence omitting total internal reflection, the
  duplicated test material construction, and `refract`'s defensive `.abs()`; none is product behavior.
- Out-of-scope items stay with their owners: the `src/vec3.rs` plan-reference comment is in
  `docs-pass.md` for the release, and `docs/requirements.md` items 8 to 13 belong to the geometry and
  output plans.
- Known carry-over: the test hit-record literals in `src/material.rs` must gain the texture fields or
  move to `HitRecord::new` when the release merges the geometry plan.
