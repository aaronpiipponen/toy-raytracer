# Materials plan - closing survey, 2026-12-08

Branch `plan-a`, surveyed revision `d4648c7` (A1 `10dca72`, A2 `ec4c5d1`, A3 `d4648c7`).
Read-only survey: four area scouts in parallel, then one independent cross-check of every claim.
Confidence is marked per item; nothing was fixed in this phase.

## Confirmed findings

### 1. The metal absorption test uses a hit the program can no longer produce - low
`src/material.rs:177-185`. The fixture's normal is `(0,0,-1)` and the incoming ray also travels
`(0,0,-1)`, so the normal points along the ray. Requirement 7 (`docs/requirements.md:23-24`) says the
normal always points against the ray, and `Sphere::hit` (`src/sphere.rs:45-51`) now enforces it.
With fuzz 0 that fixture is the only way to reach the `scattered.dot(hit.normal) <= 0.0` branch,
because a ray-facing normal always gives a reflected direction with a positive dot product. The test
therefore proves the branch condition on an unrepresentative record, not absorption on a hit the
renderer can yield. The production scene uses fuzz 0.3, where absorption is reachable.
Cross-check: confirmed; the "only reachable" wording holds for fuzz 0, not for the code globally.

### 2. The glass doc comment omits total internal reflection - low, documentation
`src/material.rs:56-57` says glass "refracts by Snell's law and reflects by Schlick's
approximation". TIR is a deterministic reflection before Schlick is consulted, and requirement 4
(`docs/requirements.md:15-16`) names it. The comment is true as far as it goes but incomplete.

### 3. Two metal tests construct the same material twice - low, test clutter
`src/material.rs:164-165` and `:180-181` each build `Metal::new(albedo, 0.0)` once as the value under
test and again inside the `Rc` stored in the hit record. `Metal::scatter` (`src/material.rs:45-53`)
never reads `hit.material`, so the second construction adds nothing.

### 4. `refract` hides an impossible negative radicand - observation, defensive tape
`src/material.rs:98` computes `(1.0 - r_out_perp.dot(r_out_perp)).abs().sqrt()`. Outside the TIR path
the radicand cannot be negative; the `.abs()` silently turns a would-be NaN into a plausible number
instead of failing loudly. Harmless today, but it is the kind of guard REPO-RULES §0 asks us not to
add by habit. It predates the survey and no observed failure depends on it.

### 5. No test covers the bounce limit or gamma 2 - observation, coverage gap
`src/main.rs:33-45` returns black at the 50-bounce limit (requirement 1) and `src/main.rs:100-102`
applies gamma 2 (requirement 5); no test asserts either. The rendered-image gate shows the result
visually, and the three-per-phase test cap is already used.

### 6. Test hit-record literals must change at the release merge - release note, not a defect
`src/material.rs:128-143` builds `HitRecord` by struct literal in the test helpers. The settled shared
shape (`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-plan-b.md`) adds `u`, `v` and `HitRecord::new`; at the
merge these literals gain both fields or move to the constructor. This is expected and named in the
shared design.

## Observations, no action recommended

- `src/hittable.rs:27` keeps `HittableList.objects` public and `src/sphere.rs:10-14` keeps all three
  `Sphere` fields public, though nothing outside their modules reads them. Pre-existing over-exposed
  surface; closing it is unrelated cleanup.
- `cos_theta` is computed in `Dielectric::scatter` (`src/material.rs:78`) and again inside `refract`
  (`:96`). The `refract(uv, n, ratio)` signature is fixed by the A2 contract; leave it.
- `src/main.rs:94` divides by `samples as f64` with no guard. A zero count would produce NaN and a
  silent black image; A3 deliberately defers validation to the output plan's command line, which must
  reject 0.
- `src/main.rs:34` passes `0.001` as the minimum hit distance inline while the other render knobs are
  constants. Cosmetic; no contract names it.
- `src/rng.rs:9` maps a seed of 0 to 1 with `seed.max(1)` and does not say so. Harmless with the fixed
  seed; it avoids the xorshift zero state.
- `Lambertian`'s scatter direction is not normalized (`src/material.rs:27`), as the A1 contract
  records. A near-cancelling draw could give a near-zero direction; not observed and not chased.
- `the_top_row_is_sky` (`src/main.rs:133-136`) only asserts blue over red, and every sky ray already
  has a blue channel of exactly 1.0. Weak but correct proof that the top row is sky.

## Out-of-scope observations (other owners)

- `src/vec3.rs:21-23`: `cross` is unused behind `#[allow(dead_code)]`, with the permanent comment
  "For the triangle normals the geometry plan adds." This is the only plan reference in product
  source, and `AGENT-INSTRUCTIONS/PLANS/plan-a/docs-pass.md` already defers it to the release.
- `docs/requirements.md` items 8 to 13 describe the geometry and output plans and are not implemented
  on this branch. Expected; this plan's items 1 to 7 are satisfied.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` describes `main.rs` as holding the command line before the
  output plan lands. The workspace file states the product target, and the release updates it when
  the command line exists.

## Test budget

12 test functions (main 3, material 5, sphere 3, rng 1); 8 added across the three phases (3, 3, 2),
each within the REPO-RULES §3a cap. No test re-implements product logic, and the glass expected
vectors are independent literals.

## Drift from the user's decisions

None. The seeded generator, the 50-bounce black limit, gamma 2, the 16 jittered samples, glass
without attenuation, the ray-facing normal and the settled shared hit-record shape all hold. The one
decision recorded in `autonomous-decisions.md` (this branch carries `front_face` and the ray-facing
normal) is implemented as written.

## User-review list

1. Finding 1 (metal absorption test fixture): recommendation is to leave it for now. It proves the
   branch condition directly; a realistic fuzz-above-zero absorption case would depend on a specific
   random draw, and the phase test caps are full. Accept it as a known low-severity limit.
2. Findings 2, 3 and 4 are small cleanups inside this plan's area. Recommendation: a single small
   remediation (adapt, not add, tests) if the user wants them addressed before the release.
3. Findings 5 and 6 need no action in this plan.
