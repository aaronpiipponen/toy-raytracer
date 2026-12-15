# Closing survey — plan-b (geometry), 2026-12-16

Survey of branch `plan-b` at `bd6411c` (B1 `e180476..c817efe`, B2r confirmation, B2
`c817efe..520b1ae`, B3 `520b1ae..bd6411c`, plus the plan-a-A2+plan-b-B2 settlement). Three
independent area scouts (hit record, planes/triangles, bounding boxes) plus one cross-check
scout; all findings cross-checked claim by claim and confirmed with no contradictions.

## Verdict

Requirements items 7–10 (`docs/requirements.md`) are implemented as contracted. No defect
requiring a remediation phase was found.

## Evidence

- **Item 7 (face side, ray-facing normal):** the sole constructor `HitRecord::new`
  (`src/hittable.rs:25-40`) sets `front_face` from the sign of
  `ray.direction.dot(outward_normal)` and flips the normal on back-face hits; all three shapes
  build records only through it.
- **Item 8 (texture coordinates):** sphere latitude/longitude (`src/sphere.rs:40-43`), plane
  projections modulo 1 via `rem_euclid` (`src/plane.rs:47-48`), triangle barycentric
  (`src/triangle.rs:31-45`); all in `0..=1` by construction.
- **Item 9 (planes and triangles):** `Plane` (`src/plane.rs`) and `Triangle`
  (`src/triangle.rs`, Möller–Trumbore, winding normal) implement `Hittable`;
  `scene()` holds one triangle in the upper-left sky (`src/main.rs:41-45`). No plane is in the
  scene yet, per B2 scope.
- **Item 10 (bounding boxes):** slab test with zero-direction handling and strict
  `t_max < t_min` rejection so flat triangles pass through (`src/aabb.rs`); sphere
  centre±radius, triangle componentwise span, plane `None`; `HittableList` tests a `Some` box
  before its object and always tests `None`-boxed objects, folding child boxes
  (`src/hittable.rs:67-100`). No epsilon, BVH, or cache.
- **Invariants:** `[dependencies]` empty in `Cargo.toml`; no `unsafe`, no threads in `src/`.
- **Final gate at `bd6411c` (run by the orchestrator for this survey):** `cargo test` 13 passed,
  `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check` clean.
  Release render (200×100 PPM): pixel column 62, row 33 is `127 127 255`; the triangle colour
  spans columns 56–69, rows 29–39, clear of both spheres — the box tests changed no hits.

## Minor gaps (inspection-correct, left untested; no remediation proposed)

- The back-face sphere test does not assert `(u, v)` for the same point, and no pole test
  exists; `acos` at `src/sphere.rs:40` is unclamped (a rounded component outside `[-1, 1]`
  would give NaN). Formulas read correctly; proportional for a hobby raytracer.
- `HittableList` skip/fold and the flat-box pass-through through `Aabb::hit` have no direct
  tests; both were verified by inspection and by the unchanged render.

## User-review list

- Accept the survey results above (recommended: no remediation phase; the gaps are
  inspection-verified and adding tests for them would spend test budget on already-correct
  behaviour).
- Repository map staleness for the release: `AGENT-INSTRUCTIONS/LOCAL/project.md:5` omits
  `plane.rs`, `triangle.rs`, `aabb.rs` (recorded in `docs-pass.md`); its `material.rs` entry
  is plan-a's, correct only after the merges.
