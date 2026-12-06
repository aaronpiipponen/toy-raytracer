# Closing survey - plan-b geometry (2026-12-06)

Tested revision: `c666275e5d47c2ea6a7d2389ad3cd84fbd4c3b31` on branch `plan-b`, clean worktree.
Scope of the survey: everything plan-b added or changed - the hit record's face side and texture
coordinates, planes and triangles, and bounding boxes - against `docs/requirements.md` items 7 to 10.
Nothing was fixed in this phase.

## Method

- One independent read-only `ops-scout` per area, run concurrently:
  - Area 1 - `src/hittable.rs`; saved at `/tmp/opencode/z1-area-1.md`.
  - Area 2 - `src/plane.rs`, `src/triangle.rs`; saved at `/tmp/opencode/z1-area-2.md`.
  - Area 3 - `src/aabb.rs`, `src/sphere.rs`, `src/main.rs`; saved at `/tmp/opencode/z1-area-3.md`.
  - Area 4 - tests and documentation; saved at `/tmp/opencode/z1-area-4.md`.
- One independent read-only `ops-scout` then cross-checked every claim from the four returns against
  the files, claim by claim: 56 claims checked, 50 confirmed, 5 rejected (all citation-level mistakes
  whose substantive claim survives), 1 uncertain (a float-representability aside whose conclusion
  survives). Saved at `/tmp/opencode/z1-crosscheck.md`.
- The rendered image was produced once from the tested revision. No gate, test, build or verification
  was rerun: B3's receipt proves `c666275`.

## Confirmed findings

- Requirement 7 holds: `HitRecord::new` (`src/hittable.rs:26-41`) sets `front_face` from
  `ray.direction.dot(outward_normal) < 0.0` and flips `normal` against the ray; every shape builds its
  record through it (`src/sphere.rs:45`, `src/plane.rs:46`, `src/triangle.rs:48`; test object at
  `src/hittable.rs:97`). The only `HitRecord` struct literal is inside the constructor
  (`src/hittable.rs:33`).
- Requirement 8 holds: sphere latitude/longitude `(u, v)` at `src/sphere.rs:41-44`; plane in-plane
  axes with `rem_euclid(1.0)` at `src/plane.rs:35-45` (test confirms `-0.25 -> 0.75`); triangle
  barycentric `(u, v)` at `src/triangle.rs:33-41`.
- Requirement 9 holds: `src/plane.rs:9-21` holds `Plane { point, normal }` with a normalized normal;
  `src/triangle.rs:9-19` holds `Triangle { a, b, c }`; both enter the scene through
  `Box<dyn Hittable>` (`src/main.rs:14,23,42-46`).
- Requirement 10 holds: `Aabb` with a slab test, a zero-direction branch and boundary-touch
  acceptance (`src/aabb.rs:20-50`); `Sphere` and `Triangle` report containing boxes
  (`src/sphere.rs:48-51`, `src/triangle.rs:51-64`), `Plane` returns `None` (`src/plane.rs:49-51`);
  `HittableList::hit` tests an object's box against `t_min..limit` before the object, always tests a
  `None` box, and cannot change the nearest hit (`src/hittable.rs:66-80`).
- Tests: 13 functions in total, growing 5 -> 7 -> 10 -> 13 across the phases; each phase added at most
  the cap of 3 (`src/aabb.rs:57`, `src/hittable.rs:115`, `src/plane.rs:58`, `src/triangle.rs:71,89`,
  `src/sphere.rs:58,70,82,93`, `src/main.rs:97,104,110`, `src/rng.rs:29`). None tests a private helper
  only; none crams unrelated behaviour; the one fake object exists to prove the culling path.
- Binding design rules hold: one `HitRecord` and one constructor; one module per shape; `aabb` is the
  first module (`src/main.rs:3`).
- Frozen contracts match the code, and no plan or phase reference appears in `src/`, `docs/` or
  `README.md`.

## Out-of-scope observations

- Requirements 1 to 6 (materials and scattering) are not implemented on this branch; `mod rng` is
  reserved for them (`src/main.rs:7-9`). Materials plan.
- Requirements 11 to 13 (PNG output, command line, progress line) are not implemented; `src/main.rs`
  writes PPM to stdout at `200x100` with no arguments (`src/main.rs:26-27,88-91`, item 12 at
  `docs/requirements.md:37-40`). Output plan.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` lists `material.rs` and a `main.rs` command line that are not
  in the current tree. It reads as the target product map shared by the other plans; see the
  user-review list.

## Unnecessary complexity, duplication and dead code

- `Aabb` derives `PartialEq`, `Debug`, `Clone` and `Copy` (`src/aabb.rs:7`); no product or test code
  compares or clones an `Aabb`, and tests compare the `Vec3` fields (`src/triangle.rs:97-98`).
  Trivial; no behaviour.
- `HittableList::bounding_box` returns `None` (`src/hittable.rs:83-85`) and no caller tests it. It is
  required by the trait, and `None` is the conservative answer for a list that may hold a plane. Not
  removable without changing the trait; not a defect.
- The honest `#[allow(dead_code)]` markers on `mod rng` (`src/main.rs:8-9`), `mod plane`
  (`src/main.rs:11-12`) and the not-yet-consumed `HitRecord` fields (`src/hittable.rs:12-21`) are
  planned future use, not dead weight to remove now.
- No duplicated intersection path, no second record constructor, and no duplicated check was found.

## Redundant checks or records

- None found in the plan's area. The box test and the shapes' own `t` range are not redundant: the box
  test is the coarse reject, the shape test decides the hit. No receipt, hash or stored record was
  added; `HitRecord` and `Aabb` are in-memory values.

## Test bloat

- None. 13 tests, every one public-behaviour or rendered-pixel proof, each phase at or under the cap.
- Coverage gaps, not defects: no test drives a plane's parallel miss (`src/plane.rs:27`), a
  zero-area/parallel triangle (`src/triangle.rs:28`), or a zero-thickness box touching a ray
  (`src/aabb.rs:43-47`). Those paths are correct by inspection, the triangle render test exercises the
  flat-box touch indirectly, and the frozen contracts did not ask for more tests.

## Stale docs

- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - names `material.rs` and a `main.rs` command line absent
  from the current tree. Pre-existing shared workspace map; likely the target product, not plan-b
  drift.
- `src/hittable.rs:45` - the `hit` doc says `t` in `t_min..t_max` (half-open), while every shape uses
  an open interval (`t <= t_min || t >= t_max`, e.g. `src/sphere.rs:33-37`). Predates this plan.
- `src/hittable.rs:48-49` - the `bounding_box` doc says `None` means "no finite box", but
  `HittableList` also returns `None` while holding finite shapes (`src/hittable.rs:83-85`).
- `src/hittable.rs:53` - "every object, hit in order of distance" describes insertion order plus box
  skipping; the nearest hit is still returned.
- `docs/requirements.md:25-27` says a plane's coordinates come from the "hit point's position"; the
  code measures the offset from the plane's stored `point` (`src/plane.rs:43-45`), as the frozen B2
  contract chose. The requirement wording is looser, not wrong.

## Drift from the user's decisions

- None. The fixed scene gains the triangle and keeps the plane out, as the approved plan states; the
  plane is supported but unused; the image after B1 and after B3 is byte-identical to its baseline; the
  render after B2 adds only the triangle.

## User-review list

1. `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - target-product entries (`material.rs`, command line) do
   not exist yet. Recommendation: leave them for the materials and output plans and the release; do
   not change them in plan-b.
2. `src/hittable.rs:45` - interval wording (open vs half-open). Recommendation: fix in the release's
   documentation pass.
3. `src/hittable.rs:48-49` - `bounding_box` `None` wording. Recommendation: same docs pass.
4. `src/hittable.rs:53` - list doc wording. Recommendation: same docs pass.
5. `src/aabb.rs:7` - unused `Aabb` derives. Recommendation: no action; standard derives on a small
   value type.
6. `docs/requirements.md:25-27` - plane coordinate wording vs the frozen offset choice.
   Recommendation: optional tightening in the release's documentation pass.

## Rendered image

- `/tmp/opencode/render-z1-final.ppm` - `200x100`, 238545 bytes, rendered once from `c666275` with
  `cargo run --release`. `/tmp/opencode/render-z1-final.png` is a scratch viewing copy only.
- `cmp` against the B3 baseline `/tmp/opencode/render-b3-before.ppm` reports no difference.
- Observed: the sky gradient, the two normal-coloured spheres (the large green ground sphere and the
  small purple-pink sphere), and the triangle in the upper right - requirements 7 to 10 visible.

## Acceptance

Accepted by the user on 2026-12-06. The user approved the findings and the rendered image and agreed
with the recommendation: leave the shared `project.md` target map for the release, and fix the three
`src/hittable.rs` documentation nits (open-interval wording at `:45`, the `bounding_box` `None`
wording at `:48-49`, and the list wording at `:53`) in the release's documentation pass. Those items
are recorded in `docs-pass.md`; none is fixed in this phase.
