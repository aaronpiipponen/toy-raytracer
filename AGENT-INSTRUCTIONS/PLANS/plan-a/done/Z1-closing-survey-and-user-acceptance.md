## Phase Z1 - Closing survey and user acceptance

**Status:** done.
**Gate level:** minimal.
**Accepted:** 2026-12-06, after the user reviewed the survey note and the rendered image.
**Surveyed revision:** `e180476..c48ec90` on branch `plan-a`, plus the approved cleanup commit
`1bbccc5`.

**Frozen contract:**
- The closing survey followed the binding method: four read-only `ops-scout` area returns, one
  independent cross-checking `ops-scout`, and the orchestrator as the note's only writer.
- The dated note is `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/closing-survey-2026-12-06.md`. It
  records the revision, evidence-backed findings, out-of-scope observations, test-budget check,
  documentation state, the rendered-image observation and the user-review list.
- The user accepted the findings and the rendered image. The approved cleanups landed in `1bbccc5`:
  the stale `#[allow(dead_code)]` on `HitRecord::front_face` was removed, and `the_top_row_is_sky`
  now renders a 20 by 10 image at four samples instead of the full frame. The fast gate passes and
  the release render is byte-identical to the accepted image.
- Reported but not fixed: the bounce-limit, gamma and Schlick coverage gaps; the metal scene
  absorption being a sparsely sampled rim; two seed-coupled material tests; and the sphere texture
  test pinning one longitude convention. They are recorded in the note for a later hardening task,
  not this plan.
- Release obligations remain: apply `PLANS/shared/plan-a-A2+plan-b-B2.md` and
  `PLANS/shared/plan-a-A3+plan-c-Z1.md` at the merge, and clear the items in `docs-pass.md`
  (`src/vec3.rs:21`, the README command, and the rendered-image gate command/fallback).
- The plan is complete and ready for the release, which closes it. It is not archived here, and
  `docs-pass.md` is not cleared here.
- Test budget: 0 test functions added, 0 changed, 0 deleted by this phase.
