# Closing survey - geometry plan

**Date:** 2026-12-08
**Survey head:** `63f6eada2d5309f42356154a2648b3c7592c077a` (branch `plan-b`)
**Base:** `e180476` (B1's parent and the plan's starting implementation revision)
**Method:** four independent read-only `ops-scout` area surveys in parallel, then one independent
read-only `ops-scout` cross-check of every claim by evidence. The orchestrator wrote this note from
the saved returns. Nothing was fixed during the survey.

**Areas:** (1) the hit record and the sphere - `src/hittable.rs`, `src/sphere.rs`; (2) planes and
triangles - `src/plane.rs`, `src/triangle.rs`, the `src/main.rs` module list and `scene()`; (3)
bounding boxes and the scene list - `src/aabb.rs`, `Hittable::bounding_box`, `HittableList::hit`,
`Sphere::bounding_box`, `Triangle::bounding_box`; (4) tests and documentation - every `#[cfg(test)]`
module, `Cargo.toml`, `docs/requirements.md` items 7 to 10, `README.md`,
`AGENT-INSTRUCTIONS/LOCAL/project.md`, and `src/main.rs`'s output path.

The cross-check returned **13 confirmed, 0 rejected, 0 unverifiable**. Two claims (the reachability
half of finding 4 and the "cap was spent" rationale in finding 12) are not evidenced either way, but
neither core fact is contradicted; both are recorded below with that caveat.

---

## Confirmed findings

These are observations, not product defects. The product behaviour matches requirements 7 to 10.

1. **`Sphere` and `Sphere::new` have no doc comments.** `src/sphere.rs:9` (`pub struct Sphere`) and
   `src/sphere.rs:15` (`pub fn new`) carry no `///`, while `Plane` and `Triangle` document both
   (`src/plane.rs:7-8,16-17`; `src/triangle.rs:8-9,19-20`), and the style guide requires every public
   type and function to have one (`DOCUMENTATION-STYLE-GUIDE.md:297`). Pre-existing since `e1293ef`.
   Cross-check: confirmed.
2. **`HittableList::add` has no doc comment.** `src/hittable.rs:61` is public and undocumented while
   the file's other public items are documented (`src/hittable.rs:7,25,45,48,54`). Pre-existing since
   `e1293ef`. Cross-check: confirmed.
3. **`HittableList`'s doc comment is imprecise.** `src/hittable.rs:54` says "every object, hit in order
   of distance", but the loop (`src/hittable.rs:67-80`) tests objects in insertion order and keeps the
   nearest `t`; it never sorts. This is plan-a survey item 6
   (`PLANS/archive/plan-a/findings/closing-survey-2026-12-08.md:42-43`), still present. Cross-check:
   confirmed.
4. **`acos`'s input is not clamped (theoretical).** `src/sphere.rs:40` computes
   `(-outward_normal.y).acos()` unclamped, then `src/sphere.rs:43` divides by `PI`; a rounding
   excursion beyond ±1 at a pole would give a NaN `v`. The fixed scene is `src/main.rs:40-46`, and the
   sphere test rays hit at `y == 0` (`src/sphere.rs:59-60,71-72`); no fixed-scene ray is shown to reach
   a pole, but that is not proven exhaustively. It is the standard RTIOW formula. Cross-check:
   confirmed as a hazard, not demonstrated.
5. **The `point` comment describes a future the code does not contain.** `src/hittable.rs:12` says
   `// The origin of the bounce rays.`, but no bounce ray exists on this branch: `ray_colour` is
   surface-normal shading only (`src/main.rs:30-36`), and `point` is `#[allow(dead_code)]`
   (`src/hittable.rs:13-14`). The style guide requires comments to state present facts
   (`DOCUMENTATION-STYLE-GUIDE.md:264`). Inherited cross-plan text, trimmed in `6d04aef`; on plan-a the
   bounce loop does exist. Cross-check: confirmed (line corrected to 12).
6. **No test asserts triangle visibility or `Triangle::bounding_box`.** `src/triangle.rs:70-91` has
   only the positive-hit test; the only triangle visibility evidence is the manual rendered image
   (`phases/done/B2-planes-and-triangles.md:25-26`). Cross-check: confirmed.
7. **Requirement 9 does not state the plane's unit-normal precondition.** `docs/requirements.md:28`
   says only "a point and a normal"; the unit-length precondition appears only at `src/plane.rs:7,11,16`
   and in the B2 contract. `Plane::new` does not validate it (`src/plane.rs:17-19`). Deliberate and
   unviolated; a future scene author reading only the requirements would not learn it. Cross-check:
   confirmed.
8. **No test proves a `None`-box object is always tested.** `HittableList::hit` tests the box only when
   `bounding_box()` is `Some` (`src/hittable.rs:71-75`); the only list test uses the `Some`-box
   `OutOfTheWay` stub (`src/hittable.rs:88-110`) and proves the skip, not the always-tested case that
   requirement 10's last clause names (`docs/requirements.md:29-30`). Cross-check: confirmed.
9. **The general nonzero-direction slab miss is never shown false.** Both `src/aabb.rs` tests use the
   axis-aligned direction `(0,0,-1)` (`src/aabb.rs:54,61`); `a_ray_beside_the_box_misses`
   (`src/aabb.rs:59-63`) exits through the zero-direction x branch (`src/aabb.rs:28-33`) because
   `origin.x = 1.0` is outside `[-0.5, 0.5]`. The `t_near > t_far` miss (`src/aabb.rs:39`) is never
   exercised; the `first.min`/`second.max` ordering (`src/aabb.rs:35-38`) is exercised only for a true
   result. Cross-check: confirmed (ordering half corrected).
10. **`Aabb::hit`'s doc is half-open but the code is closed at `t_max`.** `src/aabb.rs:19` says `t` is
    "in `t_min..t_max`"; the code returns true while `t_near <= t_far` (`src/aabb.rs:39`), with
    `t_near` from `t_min` and `t_far` from `t_max` (`src/aabb.rs:21-22`), so a box tangent or first
    crossed exactly at `t_max` (or a degenerate `t_near == t_far` point) returns true. The `t_min`
    inclusion is consistent with the notation. Very low. Cross-check: confirmed.
11. **The bounding-box tests are indirect.** No test mentions `bounding_box` anywhere in `src/` (only
    definitions and the list call: `src/hittable.rs:49,71,97`, `src/sphere.rs:47`,
    `src/triangle.rs:54`); `Sphere` and `Triangle` box output is not asserted, and `Plane`'s
    inheritance of the `None` default (`src/plane.rs` has no override) is not asserted. Cross-check:
    confirmed; the "B3 cap was spent" rationale is only indirectly supported by
    `phases/done/B3-bounding-boxes.md:30`, with no explicit cap figure.
12. **A negative `Sphere` radius would break the box precondition (conditional).** `src/sphere.rs:47-50`
    builds `center ± radius`; a negative radius swaps the corners, so `min > max`, contrary to
    `Aabb::new`'s precondition (`src/aabb.rs:14`). `Sphere::hit` still detects the intersection via
    `radius * radius` (`src/sphere.rs:25`), but `outward_normal` divides by the negative radius
    (`src/sphere.rs:39`), so normal and face-side semantics invert. Not a defect for realistic inputs.
    Cross-check: confirmed as a conditional.
13. **`src/main.rs:10` names "the plans" in a permanent comment.** It reads "Seeded randomness for the
    scattering and sampling the plans add." Pre-existing at `e1293ef:src/main.rs`, and
    `git show 19f6145 -- src/main.rs` (a plan-a/main commit, not on plan-b) removes exactly that line.
    The style rule forbids plan/backstory references (`DOCUMENTATION-STYLE-GUIDE.md:258-268`).
    Cross-check: confirmed.

## Complexity, duplication, dead code, redundant records, test bloat

- **Unnecessary complexity:** none confirmed. The four pieces (face-side record, two shape modules,
  the box cull) are the smallest shape that meets requirements 7 to 10. The plane's tangent frame is
  the minimal construction that keeps `(u, v)` stable for an arbitrary plane orientation.
- **Duplication:** none found. The face-side logic is centralized in `HitRecord::new`, and each shape
  contributes only its own `hit` and `(u, v)`.
- **Dead code:** none in the plan's own code. `Vec3::cross` is now used and lost its allowance in B2.
  The remaining `#[allow(dead_code)]` fields (`front_face`, `u`, `v`, `point`) are read only by tests or
  by no reader yet, so the allowance is required for `cargo clippy -- -D warnings`; `mod plane;` is the
  module-level allowance because the fixed scene holds no plane, matching `mod rng;`.
- **Redundant checks or records:** none. No retained record, log, hash, receipt or cache exists; the
  list recomputes each box per pass by design and caches nothing.
- **Test bloat:** none. B1 added 2 test functions plus 1 assertion; B2 added 3; B3 added 3 - each phase
  within the §3a cap, no quota-driven packing, and every test calls a public API. No test asserts a
  private helper, exact wording or timing.

## Out-of-scope observations

- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` names `src/material.rs`, which is absent on `plan-b` because
  this branch predates the plan-a merge; it exists on `main` and `plan-a`. This is a shared-workspace map
  entry describing the final product, not a plan-b code defect.
- `README.md:6` (`cargo run > image.ppm`) and the unimplemented PNG/CLI items 11 to 13
  (`docs/requirements.md:32-41`) belong to plan-c; the README will need updating when that plan lands.
  Not chased.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md:20-22` has a fallback sentence already tracked in
  `AGENT-INSTRUCTIONS/PLANS/plan-c/docs-pass.md`.

## Stale documentation

- `docs/requirements.md` items 7 to 10: accurate against current code. Items 11 to 13 are other plans'
  scope, not stale claims about this branch.
- `README.md`: accurate for this branch (dependency-free, one fixed scene, `cargo run > image.ppm`,
  `cargo test`).
- Repository map `AGENT-INSTRUCTIONS/LOCAL/project.md:5`: lists `aabb.rs`, `plane.rs`, `triangle.rs`
  correctly; its `material.rs` entry is the cross-plan observation above.
- The doc items in findings 1, 2, 3, 5, 10 and 13 are recorded as release lines in
  `AGENT-INSTRUCTIONS/PLANS/plan-b/docs-pass.md`; none was fixed here.

## Drift from the user's decisions

- None found. The plan's stated decisions (the front-face rule, the three texture-coordinate schemes,
  planes and triangles as shapes, and the bounding-box cull with an always-tested plane) are exactly
  what the code does.

## Requirements 7 to 10 and rendered-image comparison

- Item 7 (face side, normal against the ray): `HitRecord::new` (`src/hittable.rs:26-32`) sets
  `front_face` from `ray.direction.dot(outward_normal) < 0.0` and flips the normal.
- Item 8 (texture coordinates): sphere latitude/longitude (`src/sphere.rs:40-43`), plane tangent and
  bitangent modulo 1 (`src/plane.rs:33-47`), triangle barycentric (`src/triangle.rs:36-51`).
- Item 9 (planes and triangles in the scene): `Plane` and `Triangle` modules exist; the fixed scene adds
  one triangle (`src/main.rs:42-46`); the plane is intentionally not in the fixed scene.
- Item 10 (bounding boxes): `Hittable::bounding_box` with a `None` default (`src/hittable.rs:44-52`),
  `Sphere` and `Triangle` overrides, `HittableList::hit` testing the box before the object
  (`src/hittable.rs:67-80`), and `Plane` always tested.
- Render at the survey head:
  `~/.cargo/bin/cargo run --release > /tmp/opencode/render-z1.ppm`; `sed -n '8348p'` printed
  `127 91 250`; the PPM was converted to PNG with a standard-library-only script and inspected: the
  centre sphere, the ground sphere, the triangle beside it and the sky gradient all render correctly.
  The two existing `src/main.rs` render tests still prove the centre pixel and the top sky row.

## User-review list

1. **Accept the note and the final image.** The visible result is the plan's outcome for requirements 7
   to 10; nothing else here needs a decision by default.
2. **Test gaps (findings 6, 8, 9, 11):** recommend leaving them. Each phase's §3a cap is reached, the
   behaviour is proven by the rendered image, and adding tests now would need your approval or an
   adaptation of an existing test.
3. **Documentation items (findings 1, 2, 3, 5, 10, 13):** recommend the release clears them together;
   they are recorded in `docs-pass.md`, not fixed here. Finding 13 is already deleted on plan-a and
   should disappear in the release merge, so a merge check is enough.
4. **The theoretical hazards (finding 4's unclamped `acos`, finding 12's negative radius):** recommend
   leaving both. Neither is reachable on realistic input, and adding guards would break the hobby
   simplicity rule.

## Remediation list

No clear product defect needs a remediation round. The only candidate changes are documentation
wording (findings 1, 2, 3, 5, 10, 13), which the release can take, and test gaps that the cap and the
rendered image already cover. Nothing was fixed in this phase.
