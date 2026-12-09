# Closing survey - Geometry plan (plan-b)

- **Date:** 2026-12-09
- **Revision surveyed:** `9385184`, branch `plan-b`, clean tree. One survey remediation followed as
  commit `040ddbf` (a one-line comment wording change in `src/main.rs`); the code and output are
  unchanged by it.
- **Scope:** everything this plan added or changed: the hit record's face side and texture
  coordinates (`src/hittable.rs`), `Plane` and `Triangle` (`src/plane.rs`, `src/triangle.rs`),
  `Aabb` and box-before-hit dispatch (`src/aabb.rs`, `src/hittable.rs`), scene and module wiring
  (`src/main.rs`), the 13 tests, and the permanent docs (`docs/requirements.md`, `README.md`).
- **Method:** four independent read-only area scouts ran in parallel (record and shapes; bounding
  boxes and culling; tests, docs and rules; plan state and evidence). One further independent
  read-only scout then re-opened and re-derived every claim and requirement verdict. Only confirmed
  claims appear below; each finding carries its cross-check label.

## Requirement verdicts

| Requirement | Verdict | Evidence |
|---|---|---|
| 7 - every hit records the front face and the normal always points against the ray | holds | `src/hittable.rs:26-32` derives `front_face` from `d·n < 0` and flips the outward normal; front and back tests at `src/sphere.rs:57-79` |
| 8 - every hit records `(u, v)` in 0..=1: sphere latitude/longitude, plane in-plane axes modulo 1, triangle barycentric | holds | sphere `src/sphere.rs:40-43` (test `0.25, 0.5`), plane `src/plane.rs:35-43` (test `0.25, 0.7`), triangle `src/triangle.rs:26-47` (test `0.25, 0.25`) |
| 9 - the scene can hold infinite planes and triangles | holds | `src/plane.rs`, `src/triangle.rs`, and the triangle in `src/main.rs:41-45`; the fixed scene keeps no plane, as B2 fixed |
| 10 - every object reports a box, the list tests it before the object, an infinite plane has none and is always tested | holds | `src/aabb.rs:20-41`; the four `bounding_box` impls (`src/hittable.rs:81-83`, `src/sphere.rs:47-50`, `src/plane.rs:47-49`, `src/triangle.rs:50-62`); box-first dispatch `src/hittable.rs:68-76`; tests `src/aabb.rs:48-55`, `src/sphere.rs:99-109`, `src/triangle.rs:88-102` |

Requirements 11-13 (PNG output, command line, progress line) are honestly unmet at this head and
are outside plan-b's stated scope (`full-plan.md:5-7`); another plan owns them.

## Verification at the surveyed revision

- Fast gate at `9385184` and again after `040ddbf`: `cargo build`, `cargo test` (13 passed), `cargo
  clippy -- -D warnings`, `cargo fmt --check`, `git diff --check` all pass.
- Rendered image: `cargo run --release` is byte-identical to the pre-B3 render, SHA-256
  `eb9dd8f828528764d90ab75bbc58d474ef24ccd92da0f3f6a56e93c4790582c9` for both.
- Final image for the user: `/tmp/opencode/plan-b-final.png` (and `.ppm`): two spheres and the added
  triangle, coloured by surface normal.

## Findings

Every finding below carries its cross-check label. None is a defect in the shipped behavior; only
one small remediation was made.

### Record and shapes

1. **`HitRecord` fields are public - CONFIRMED, convention only.** All fields are `pub`, so
   "`HitRecord::new` is the only constructor" is enforced by review, not the compiler. All three
   shapes call the constructor and the only struct literal is inside it, so no defect exists.
2. **`src/sphere.rs:40` `acos(-outward_normal.y)` is unclamped - CONFIRMED, low risk.** A pole hit
   with unlucky rounding could give a NaN `v`; `(u, v)` are unread by product code today, so there
   is no visible effect and no speculative clamp was added.
3. **`src/plane.rs:35-41` in-plane basis is sound - CONFIRMED.** For a unit normal the helper switch
   at `|n.x| > 0.9` keeps the cross products non-degenerate on every normal.

### Bounding boxes and culling

4. **`src/aabb.rs:28-37` latent `-0.0` face case - CONFIRMED, not reachable.** With a direction
   component of exactly `-0.0` and the ray origin on that axis's box face, a `0 * -inf` NaN can
   spuriously cull a tangential ray. The fixed camera produces no zero direction component at
   200x100 (minimum `|dx| = 0.01005`, `|dy| = 0.01010`, `|dz| = 1`), so no pixel can change today.
   It would matter only once later phases add scattered rays that lie exactly on a box face; that is
   outside this plan's fixed-camera scope and fixing it now would be speculative, so no code was
   added. It makes B3's frozen wording "a zero direction component needs no special case" overbroad
   in this one degenerate sense; the code follows the contract's instruction not to special-case it.
5. **`src/aabb.rs:28-37` `+0.0`/infinite `t_max` case - CONFIRMED, harmless.** A zero component with
   the origin outside the slab and infinite `t_max` can fail to cull (it calls `hit` anyway), which
   cannot change output.
6. **Culling integration is covered only by the image gate - CONFIRMED, accepted.** `Aabb::hit` has a
   direct unit test and the shape boxes are tested; the `HittableList` skip path itself is covered by
   the byte-identical render. The phase test cap was already used and the behavior is exercised by
   every pixel, so no fourth test was added.

### Tests, docs, rules and state

7. **Test budget - CONFIRMED.** B1 added 2 tests and changed 1; B2 added 3 and changed 0; B3 added 3
   and changed 1; nothing was deleted. Every added test asserts real hit geometry, a box, or a
   requirement, and none is padding.
8. **`src/main.rs:9` plan-referencing comment - CONFIRMED, remediated.** The pre-existing comment
   "the scattering and sampling the plans add" violated the no-plan-reference rule. It predates this
   plan (`e1293ef`), and it was reworded to "Seeded randomness for scattering and sampling." in
   commit `040ddbf`; a comment-only change, gates re-run clean.
9. **Pre-existing dead code - CONFIRMED, not this plan's.** `Vec3`'s elementwise `Mul<Vec3>` has no
   call site; it predates the plan. No new dead code was added.
10. **`#[allow(dead_code)]` sites - CONFIRMED, genuine.** `point`, `front_face`, `u`, `v`, `mod
    plane` and `mod rng` are unused by product code until later plans; the stale allow on `Vec3::cross`
    was correctly removed when triangles began using it.
11. **Plan state and hygiene - CONFIRMED.** B1/B2/B3 are `done`, their files live only under
    `phases/done/`, `SV`/`REL` are `ready`; HEAD is on branch `plan-b`, worktree clean, no plan or
    workflow material is tracked in the project repo, and `main` holds none of this branch's commits.
12. **Hard invariants - CONFIRMED.** `Cargo.toml` dependencies stay empty, no `unsafe`, no threads,
    and randomness remains confined to the seeded `src/rng.rs`.
13. **Decision record paths - CONFIRMED, historical.** `autonomous-decisions.md` D1/D3 name phase
    paths that have since moved under `phases/done/`; they are point-in-time records, not live links.

## Remediation applied

- `src/main.rs:9` comment reworded to drop the plan reference (commit `040ddbf`). No other change was
  justified; every other finding is pre-existing, out of scope, or a harmless latent edge.

## User review

- **Accept the survey:** the plan's geometry behavior is correct for requirements 7-10, the gates are
  green, and the final render is unchanged except for the intended triangle.
- **Image acceptance:** `/tmp/opencode/plan-b-final.png` shows the two spheres and the triangle to the
  right of the sphere. This is the run's visual acceptance artifact.
- **No product decision is open.** Requirements 11-13 belong to the output plan, and the latent
  `-0.0` box case is deliberately left to the phase that first emits scattered rays.
