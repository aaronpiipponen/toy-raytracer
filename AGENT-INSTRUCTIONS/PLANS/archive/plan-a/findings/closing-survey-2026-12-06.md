# Closing survey - materials plan (plan-a)

**Date:** 2026-12-06
**Tested commit:** `829acaa` on branch `plan-a` (A1 `94bb285`, A2 `5b7b81e`, A3 `829acaa`).

## Method

One independent read-only `ops-scout` per area, run in parallel, over the whole area the plan
changed (not a diff-only review): (1) `src/material.rs` and the material rules; (2)
`src/hittable.rs`, `src/sphere.rs` and the material seam; (3) `src/main.rs`, `src/rng.rs` and
`src/camera.rs`; (4) tests, `docs/requirements.md`, `README.md`, the frozen contracts and the plan's
decisions. One independent read-only `ops-scout` then cross-checked every claim against the files:
28 confirmed, 0 rejected, 0 uncertain. Saved returns: `/tmp/opencode/z1-area-1.md` ..
`z1-area-4.md` and `/tmp/opencode/z1-crosscheck.md`.

Nothing was fixed in the survey. The findings below are exactly as found; the one clear defect
(repository map) was corrected by the orchestrator after the survey, recorded under "Stale docs".

## Confirmed findings

- **Requirements 1-4 hold** (`src/material.rs:26-30,47-56,73-91`). Diffuse scatters around the
  normal and keeps its albedo; metal reflects about the normal with fuzz and absorbs a reflection
  into the surface; glass refracts by Snell's law, reflects on total internal reflection, chooses
  reflection by Schlick's approximation, and attenuates white. Confirmed.
- **Requirements 1, 5, 6 hold** (`src/main.rs:33-46,84,89-94,100-102`). Attenuation product, sky on
  a miss, black on absorption and at the 50-bounce limit; average of 16 jittered samples by default;
  gamma 2 via square root; one seeded generator for every random value. Confirmed.
- **The material seam is clean** (`src/hittable.rs:15`, `src/sphere.rs:17,49`, `src/main.rs:35,57-76`).
  `HitRecord` carries `Rc<dyn Material>`, `Sphere::new` requires a material, every scene object has
  one, and the render loop scatters without knowing the object. Confirmed.
- **Tests are within the budget and meaningful** (`src/material.rs`, `src/sphere.rs`, `src/main.rs`,
  `src/rng.rs`). A1 added 3, A2 added 2, A3 added 2; the §3a cap is 3 per phase. Tests cover public
  `scatter`/`hit`/`render` behavior, not private helpers. Confirmed.
- **`docs/requirements.md` and `README.md` are accurate** for requirements 1-6 at `829acaa`.
  Confirmed.

## Out-of-scope observations

- `src/sphere.rs:48` returns the outward normal, so requirement 7 ("the normal always points against
  the ray", plus a face side) is not met. This belongs to the geometry plan; plan-a's binding design
  rules record that the release adapts `Dielectric` to `front_face` when that lands.
- `src/vec3.rs:21-22` keeps a permanent comment naming a plan, above the unused `cross` that the
  geometry plan will use. Already deferred to the release in `docs-pass.md`; do not fix here.
- `src/rng.rs:9` coerces a zero seed to 1, and `src/camera.rs:18,34` stores and subtracts an origin
  that is always zero. Both pre-date this plan and are harmless; noted, not plan-a work.

## Unnecessary complexity, duplication and dead code

- `src/material.rs:82,101` - the incident cosine is computed in `Dielectric::scatter` and recomputed
  identically inside `refract`. Low; could pass the value in. Behaviour is correct.
- `src/material.rs:28-29` - a diffuse direction that exactly cancels the normal would be a zero
  vector (division by zero downstream). Negligible probability; deliberately unguarded per the
  phase's simplicity rule. No action.
- No dead code inside the plan's area (`grep` for `allow(dead_code)`/`todo`/`unimplemented` in
  `material.rs`, `hittable.rs`, `sphere.rs` finds none).

## Redundant checks or records

- `src/material.rs:103` - the `.abs()` before `sqrt` in `refract` guards a radicand that the
  non-total-internal-reflection branch already makes non-negative. Low; part of the refraction
  formula as written. No action.
- `src/material.rs:34-43` - `fuzz` is documented as 0..=1 but never validated. That is the settled
  A1 decision (no clamping); the scene passes 0.3. No action.
- No retained records, receipts or stored fields were added by this plan.

## Test bloat

- `src/material.rs:133-140` (helper) with duplicates at `:147,167,185,195,212` - each material test
  builds the material twice; the `Rc` placed on the `HitRecord` is never read because `scatter`
  uses only `hit.normal`/`hit.point`. Low: a misleading fixture, easily collapsed by sharing one
  `Rc`. Not worth a phase on its own.

## Stale docs

- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` described `material.rs` as "the `Material` trait and the
  diffuse and metal materials", omitting glass, which A2 added. This is the workspace repository
  map, a source of truth. **Corrected after the survey** to name the diffuse, metal and glass
  materials.

## Drift from the user's decisions

- None. The code follows every settled decision: `Rc<dyn Material>`, glass on today's outward normal
  (face side deferred to the release), one seeded generator, 16 samples by default, gamma 2,
  materials as one trait with three implementations.

## User-review list

- No user-owned decision is required. The only clear defect was the repository-map wording, now
  corrected. The remaining low-severity notes (recomputed cosine, defensive `.abs()`, duplicate test
  fixture) are optional cleanup, not required for the plan's requirements; the geometry items
  (face side, `cross` comment) stay with the geometry plan and the release.

## Rendered image

- Rendered from `829acaa`: `/tmp/opencode/z1-render.png` (converted from
  `/tmp/opencode/z1-render.ppm`, 200x100 at 16 samples). It shows the matte red centre sphere, the
  matte ground, the glass sphere on the left bending the horizon, the metal sphere on the right,
  and the sky gradient. Slight grain remains at the 16-sample default, as expected.

## Acceptance

- User accepted the survey findings and the rendered image on 2026-12-06.
