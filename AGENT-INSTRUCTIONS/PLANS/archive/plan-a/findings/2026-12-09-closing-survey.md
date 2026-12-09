# Closing survey - materials plan (2026-12-09)

Written by the plan orchestrator from the four saved area returns and the cross-check below.
Range surveyed: `e180476..c55141a`, plus the survey's comment-only commit `3b9d8ff`.

## Scope and method

Binding survey method: one independent read-only `ops-scout` per area (materials module; hit record,
shapes and render pipeline; tests and documentation; hard invariants and repository hygiene), run in
parallel, then one independent read-only `ops-scout` cross-checking every claim with evidence. No
implementer or other child wrote this note.

Saved returns:
- `findings/2026-12-09-survey-materials-module.md`
- `findings/2026-12-09-survey-record-and-render.md`
- `findings/2026-12-09-survey-tests-and-docs.md`
- `findings/2026-12-09-survey-invariants-hygiene.md`
- `findings/2026-12-09-survey-cross-check.md`

## Verdict

The materials plan is correct and complete at its tested head. No code defect, no missing required
behavior and no scope drift was found in the plan's own change. All hard invariants hold:
`Cargo.toml` has no dependency, `src/` has no `unsafe`, rendering is single-threaded, all randomness
comes from the one seeded `Rng`, and two renders are byte-identical. The 12 tests cover the required
material, render and reproducibility behavior within the budget. Requirements items 1-6, `README.md`
and the repository map are accurate for the implemented behavior. History is four linear commits on
`plan-a`, touching only `src/`.

The final image (200x100, 16 samples) shows a light-blue sky, a pale grey ground, a matte red-brown
centre sphere, a metal sphere on the right and a glass sphere on the left showing the background, with
smooth edges. A copy is at `/tmp/opencode/plan-a-final.png` for the user's acceptance.

## Fixed during the survey

- Release carry-over wording in `full-plan.md`, `phases/done/A2-glass.md` and
  `autonomous-decisions.md`: the geometry plan makes `HitRecord.normal` ray-facing, so the merge must
  use `front_face` for entering and the record's normal directly, dropping glass's local leaving flip.
  The earlier wording named only the entering test, which would have left a wrong leaving normal.
- `src/material.rs` `Dielectric` doc comment now says it also reflects at a grazing angle
  (`3b9d8ff`, comment only; fast gate rerun green).
- The invariants scout's carry-over drift bullet is resolved; the current files carry the corrected
  wording.

## Release carry-overs (not defects at this head)

- **Constructor merge.** plan-b's draft `HitRecord::new` predates A1: it has no `material` field and
  its sphere tests call a two-argument `Sphere::new`. The release must extend the constructor to carry
  the material, keep the material argument on `Sphere::new`, and update the six material-test record
  literals and the sphere tests. plan-b records no carry-over for this seam.
- **Leaving-refraction check.** No HEAD test can detect a wrong leaving normal, because reflection is
  sign-invariant. The release must verify the merged `Dielectric` directly; a new test would need the
  user's approval because A2 used its phase test budget.
- **Existing deferrals.** `docs-pass.md` holds the pre-existing `src/vec3.rs:21` plan-reference
  comment. `project.md:5` describes a command line that the output plan adds, and `src/main.rs:1`
  still says PPM while the output plan will add PNG; both belong to the output plan.

## User-review list

1. Accept or reject the survey result above, including that the release should own the two merge
   carry-overs named here.
2. Accept the final rendered image at `/tmp/opencode/plan-a-final.png` as the materials plan's scene.
