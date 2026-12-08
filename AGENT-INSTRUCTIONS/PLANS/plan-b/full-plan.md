# Geometry Plan

> **Status:** scoped forward plan on branch `plan-b`.
> **Scope:** what a hit records and which shapes exist: the front-face flag, texture coordinates,
> planes, triangles and bounding boxes (`docs/requirements.md` items 7 to 10).
> **Out of scope:** materials and scattering (the materials plan); the PNG writer, the command line
> and progress output (the output plan).
> **Target:** a correct, small hobby raytracer.
>
> **How to use this plan:** expand exactly one phase into an implementation-grade phase from
> current code before coding. The user-test phase is never detailed.

## Phase status

| Phase | Title | Status | Gate level | Depends on | Phase file | Exit state | Move-on gate |
|---|---|---|---|---|---|---|---|
| B1 | Face side and texture coordinates | done | standard | - | `phases/done/B1-face-side-and-texture-coordinates.md` | every hit records its face side and (u, v) | gates green |
| B2 | Planes and triangles | done | standard | B1 | `phases/done/B2-planes-and-triangles.md` | the scene can hold planes and triangles | gates green, rendered image shows a triangle |
| B3 | Bounding boxes | done | standard | B2 | `phases/done/B3-bounding-boxes.md` | the scene list skips objects whose box the ray misses | gates green, same image as before |
| Z1r | Closing survey and user acceptance | active | minimal | B1 + B2 + B3 | `phases/Z1r-closing-survey-and-user-acceptance.md` | the user accepts the result | the user accepts |
| Z1 | Closing survey and user acceptance | not applicable | minimal | B1 + B2 + B3 | - | - | - |
| UT | User test | ready | - | - | - | the user ran /user-test and its approved CLI problems have one remediation phase | the user approves the merged report and its remediation is done |

## How to implement this plan

Read `docs/requirements.md` and the code a phase touches before detailing it. Never invent a name.
Commit whenever useful. Run the fast gate in `AGENT-INSTRUCTIONS/LOCAL/gates.md`.

## Binding design rules

- `HitRecord` in `src/hittable.rs` stays the one record every shape returns. A helper on it sets
  the normal against the ray and records the face side, so every shape does it the same way.
- One module per shape in `src/`.

## Starting state

`HitRecord` in `src/hittable.rs` holds `t`, `point` and the outward `normal`; `Sphere` in
`src/sphere.rs` builds it. `HittableList` tests every object. `Vec3::cross` exists and is unused.

## Scoped phases

### B1 - Face side and texture coordinates

`HitRecord` gains `front_face` and `u`, `v`. A helper sets the normal against the ray from the
outward normal. `Sphere` fills (u, v) from latitude and longitude. The normal-colouring in
`src/main.rs` keeps working.

### B2 - Planes and triangles

`src/plane.rs` (a point and a normal; (u, v) from the hit position along two in-plane axes, modulo
1) and `src/triangle.rs` (three vertices, Möller-Trumbore; (u, v) barycentric). The scene adds a
triangle.

### B3 - Bounding boxes

An `Aabb` type, a `bounding_box` method on `Hittable` returning `Option<Aabb>` (none for a plane),
and `HittableList` testing a box before its object.

### Z1r - Closing survey and user acceptance

The binding closing survey of everything the plan added or changed: one read-only `ops-scout` per
area in parallel, then one independent `ops-scout` cross-checking every finding against the code, and
the orchestrator writes the dated note in `findings/`. Findings go to the user; none are fixed in
this phase. Under `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-Z1.md`, the survey confirms that
the six-field record, the ray-facing normal and the `(u, v)` shape match the plan-b half of the
shared design, and it reports the `material` field and the `Copy` derive as release work. Also
render the scene, compare it with the requirements, and ask the user to accept.

### UT - User test

A couple of CLI checks of the program on this branch, run after the closing survey. The user runs
`/user-test`, and the suite is written just before the run. The seed's
`AGENT-INSTRUCTIONS/LOCAL/user-test.json` holds the exact commands and no locks. The phase has no
phase document, advancer or implementer. The report's approved non-interactive problems get one
remediation phase. No shadow session starts.

## Carry-overs

None.
