# Geometry Plan

> **Status:** scoped forward plan on branch `plan-b`.
> **Scope:** what a hit records and which shapes exist: the front-face flag, texture coordinates,
> planes, triangles and bounding boxes (`docs/requirements.md` items 7 to 10).
> Every phase runs requirement 14's `cargo build`, `cargo test`, `cargo clippy -- -D warnings` and `cargo fmt --check` as its fast gate; the closing survey records the final passing run.
> **Out of scope:** materials and scattering (the materials plan); the PNG writer, the command line
> and progress output (the output plan).
> **Target:** a correct, small hobby raytracer.
>
> **How to use this plan:** expand exactly one phase into an implementation-grade phase from
> current code before coding. The cleanup rows are never detailed.

## Phase status

| Phase | Title | Status | Gate level | Depends on | Phase file | Exit state | Move-on gate |
|---|---|---|---|---|---|---|---|
| B1 | Face side and texture coordinates | done | standard | - | `phases/done/B1-face-side-and-texture-coordinates.md` | every hit records its face side and (u, v) | gates green |
| B2r | Confirm the hit record shape | done | minimal | B1 | `phases/done/B2r-confirm-the-hit-record-shape.md` | the branch record matches the shared shape without the material parameter | gates green |
| B2 | Planes and triangles | done | standard | B2r | `phases/done/B2-planes-and-triangles.md` | the scene can hold planes and triangles | gates green, rendered image shows a triangle |
| B3 | Bounding boxes | done | standard | B2 | `phases/done/B3-bounding-boxes.md` | the scene list skips objects whose box the ray misses | gates green, same image as before |
| SV | Closing survey | active | - | - | - | the survey note is accepted, or its remediation is done | the user accepts the survey results and its remediation is done |
| REL | Release | ready | - | - | - | the release is complete and the plan is archived | the user runs `/release` and it completes |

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

## Cleanup

The plan ends with the cleanup stage: `SV` surveys the face-side and texture record, the new shapes and bounds, and the tests and docs this plan changed; `REL` releases and archives the plan. The survey includes the final rendered image and the user's acceptance of it. These rows are never detailed; the `cleanup` skill holds the instructions.

## Carry-overs

None.
