# Autonomous decisions (continued)

## 2026-12-09 - Closing survey

1. No remediation phase. The four area scouts and the single cross-check found no code defect, missing
   required behavior or scope drift at the tested head. The only live issues were documentation
   wording, fixed directly under the survey's small-change rule.
2. Corrected the release carry-over in `full-plan.md`, `phases/done/A2-glass.md` and this file: the
   geometry plan makes the normal ray-facing, so the merge uses `front_face` for entering and takes
   the record's normal directly, dropping glass's local leaving flip.
3. Fixed the one-line `Dielectric` doc comment that omitted grazing Schlick reflection (commit
   `3b9d8ff`, comment only; fast gate rerun green).
4. Recorded two release carry-overs instead of acting on them now: plan-b's draft `HitRecord::new` and
   two-argument `Sphere::new` must be reconciled with A1's material field; and no test can detect a
   wrong leaving normal, so the release verifies the merged `Dielectric` directly. Adding a
   leaving-refraction test would exceed A2's used test budget, which needs the user's approval.
5. Left plan-b, plan-c and the vector/PNG/CLI seams untouched as out of scope. The pre-existing
   `src/vec3.rs:21` plan-reference comment stays in `docs-pass.md` for the release.
