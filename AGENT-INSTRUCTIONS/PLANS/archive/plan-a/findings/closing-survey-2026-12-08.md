# Closing survey - materials plan

**Date:** 2026-12-08
**Survey head:** `afdc56be91063f1a9e2c69a4b126f2f667bfacd1` (branch `plan-a`)
**Base:** `e180476` (A1's parent)
**Method:** four independent read-only `ops-scout` area surveys in parallel, then one independent
read-only `ops-scout` cross-check of every claim by evidence. The orchestrator wrote this note from
the saved returns. Nothing was fixed during the survey.

**Areas:** (1) `src/material.rs` and the `Material` trait; (2) `src/hittable.rs` and `src/sphere.rs`;
(3) `src/main.rs` and `src/rng.rs`; (4) tests and documentation.

The cross-check returned **16 confirmed, 0 rejected, 0 unverifiable**. Subtle points it added are
included below.

---

## Confirmed findings

These are observations, not product defects. The product behaviour matches requirements 1 to 6.

1. **Metal fuzz has no direct test.** Both metal tests build `Metal::new(..., 0.0)` (`src/material.rs:152`,
   `src/material.rs:166`), so `random_unit_vector(rng) * self.fuzz` (`src/material.rs:47`) is exercised
   only as a zero term. The scene's fuzz `0.3` (`src/main.rs:69`) is covered visually by the rendered
   image, not by a unit assertion. Cross-check: confirmed.
2. **The straight-on glass test cannot tell refraction from reflection.** It accepts `z` within `1e-9`
   of either `+1` or `-1` (`src/material.rs:198-201`), so an always-reflecting implementation would
   pass. The oblique total-internal-reflection path is tested (`src/material.rs:174-186`); the
   non-TIR oblique/Schlick refraction path is not. Cross-check: confirmed.
3. **`refract`'s `.abs()` is a numerical guard, not a logic branch** (`src/material.rs:96`). The
   caller reaches `refract` only when `cannot_refract` is false (`src/material.rs:80-84`), so the
   radicand is non-negative by construction; the `abs` only protects against float rounding at the
   exact critical angle. Harmless; kept. Cross-check: confirmed, with that numerical caveat.
4. **`cos_theta` is computed twice**, once in `Dielectric::scatter` (`src/material.rs:77`) and once in
   `refract` (`src/material.rs:94`). The reusable standalone helper signature A2 fixed requires it;
   not worth changing. Cross-check: confirmed.
5. **Documented ranges are not validated.** Requirement 3 and the `Metal` doc say fuzz is in `0..=1`
   (`docs/requirements.md:13`, `src/material.rs:32`), and `Dielectric` carries a refractive index, but
   neither constructor checks its value (`src/material.rs:39-41`, `src/material.rs:62-64`). Every
   in-repo caller passes a valid literal (`0.3` `src/main.rs:69`, `1.5` `src/main.rs:74`). Hobby-scale
   choice, no live defect. Cross-check: confirmed.
6. **`HittableList`'s doc comment is imprecise.** It says "every object, hit in order of distance"
   (`src/hittable.rs:23`), while the loop tests objects in insertion order and keeps the nearest `t`
   (`src/hittable.rs:36-44`). Pre-existing text. Cross-check: confirmed.
7. **Some public fields are wider than needed.** `Sphere`'s fields and `HittableList::objects` are
   `pub` with no external reader (`src/sphere.rs:11-13`, `src/hittable.rs:26`); `HitRecord`'s fields
   do have cross-module readers. Pre-existing style, no functional impact. Cross-check: confirmed.
8. **No test asserts material propagation.** `Sphere`'s two tests check distance, normal and a miss
   (`src/sphere.rs:64-80`); none checks `hit.material`, none hits from inside a sphere. The material
   seam is exercised indirectly by every rendered image. Cross-check: confirmed.
9. **`Rng::new`'s `seed.max(1)` is load-bearing**, not dead defensive code: xorshift64* on an all-zero
   state stays zero (`src/rng.rs:8-18`). No in-repo caller passes 0 today. Cross-check: confirmed.
10. **`next_u64` is `pub` and used only by `next_f64` and the RNG test** (`src/rng.rs:12`). Not dead
    code; note only. Cross-check: confirmed.
11. **`samples == 0` would divide by zero** at `src/main.rs:93`. This is explicitly out of scope: A3
    declares no zero-sample guard, and the output plan owns `--samples` validation. Cross-check:
    confirmed as declared scope.

## Complexity, duplication, dead code, redundant records, test bloat

- **Unnecessary complexity:** none confirmed. The four-channel structure (materials, record seam,
  render loop, seeding) is the smallest shape that meets requirements 1 to 6.
- **Duplication:** only the `cos_theta` note above; no duplicated material math.
- **Dead code:** none in the plan's own code. `Vec3::cross` is outside this plan (below).
- **Redundant checks or records:** the `Rng` zero-state guard and the `refract` `abs` are justified
  above; no retained record, log, hash or receipt exists.
- **Test bloat:** none. A1 added 3 tests (the §3a cap), A2 added 2, A3 added 1 and adapted 1; all use
  public behaviour; none asserts a private helper, exact wording or timing. A1 also deleted the
  obsolete normal-colouring test with its code.
- **Randomness:** whole-crate check confirms every draw comes from the one seeded `Rng`; no other
  entropy source exists.

## Out-of-scope observations

- `docs/requirements.md:23-30` items 7 to 10 (front-face flag, texture coordinates, planes and
  triangles, bounding boxes) are not implemented. `full-plan.md` defers "new shapes, face sides and
  texture coordinates, bounding boxes" to the geometry plan by feature name. Expected, not a materials
  defect.
- `src/vec3.rs:21` keeps the comment "For the triangle normals the geometry plan adds." A permanent
  comment must not name a plan; it stays recorded in `docs-pass.md` for the release.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` and `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md:5` both
  describe `src/main.rs` as holding the command line, which does not exist yet (the output plan adds
  it). Recorded in `docs-pass.md` for the release.

## Stale docs

- `docs/requirements.md` items 1 to 6: accurate against current code. Items 7 to 13 are future plans'
  scope, not stale claims about this branch.
- `README.md`: accurate (dependency-free, one fixed scene, `cargo run > image.ppm`, `cargo test`).
- Repository map `AGENT-INSTRUCTIONS/LOCAL/project.md:5`: the command-line claim is inaccurate today;
  now listed in `docs-pass.md`.
- `docs-pass.md`: still holds the open `src/vec3.rs:21` item, unfixed.

## Drift from the user's decisions

- The plan text had three leftover sentences requiring a coordinator settlement of the glass face-side
  shape. No other plan runs beside this one and no coordinator watches the run, so the orchestrator
  corrected all three during the survey (binding rule, A2 scoped section, Carry-overs) and recorded the
  change in `autonomous-decisions.md`. No code changed.
- The 16-sample glass sphere is present but low-contrast against the bright sky, because its specular
  and refracted rays average near the background. This is correct at one scene and 16 samples, not a
  drift or a defect; it is part of the image the user is accepting.

## User-review list

1. **Accept the note and the final image.** The visible result is the plan's outcome for requirements
   1 to 6; nothing else here needs a decision by default.
2. **Test gaps (items 1 and 2 above):** recommend leaving them as they are. The §3a cap is reached for
   A1, the behaviour is proven visually by the rendered image, and a remediation would have to adapt an
   existing test rather than add one. Say so if you want that adaptation anyway.
3. **`HittableList` doc wording (item 6)** and the two `docs-pass.md` wording items are release/doc
   work, not product changes; recommend the release clears them together.

## Remediation list

No clear product defect needs a remediation round. The only candidate small fixes are wording/doc
items (`src/hittable.rs:23` comment, the two `docs-pass.md` lines), which the release can take.
Nothing was fixed in this phase.
