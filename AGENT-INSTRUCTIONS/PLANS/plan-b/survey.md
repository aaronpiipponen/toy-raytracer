# Closing survey - plan-b (geometry)

- **Date:** 2026-12-09.
- **Branch:** `plan-b`, head `08f98f5`, range `e180476..08f98f5`.
- **Scope surveyed:** the hit record's face side and texture coordinates; the plane and triangle
  shapes and their placement in the fixed scene; the bounding boxes and the scene list's box gate;
  and the tests, docs, repository rules and plan state this plan produced.

## Method

Four independent read-only `ops-scout` area reports (hit record and sphere UV; plane and triangle;
bounding boxes; tests, docs, rules and plan state), run in parallel, then one independent read-only
cross-check scout that verified every claim against the files and looked for what the areas missed.
The orchestrator wrote this note from the saved returns and inspected the reported evidence.

## Verification evidence

- Fast gate at `08f98f5`, worktree clean: `cargo build`; `cargo test` (13 unit tests, all pass);
  `cargo clippy -- -D warnings`; `cargo fmt --check`; `git diff --check`.
- Rendered-image gate: `cargo run --release > /tmp/opencode/survey/render.ppm` writes a `P3` image,
  `200 100`; `file` reports a Netpbm image; 580 pixels of the triangle's `(127,127,255)` normal
  colour sit in rows 1-19, columns 71-128, above the sphere. Repeated release renders are
  byte-identical.
- B3's image is byte-identical to the B2 head image (`cmp` silent), so the box gate skips no real
  hit.
- Repository invariants: `Cargo.toml` has no dependency; no `unsafe`; rendering is single-threaded;
  the seeded generator is unchanged. B1, B2 and B3 commits (`8595aac`, `3c7692e`, `08f98f5`) are
  reachable only from `plan-b`; `main` has none. The range touches exactly seven `src/` files.

## Result

Requirements 7, 8, 9 and 10 are met:

- Every hit records the face side and `(u, v)`; `normal` always faces against the ray;
  `HitRecord::new` is the only record constructor.
- Sphere `(u, v)` come from the outward normal's latitude and longitude, so a front and a back hit
  of the same point agree; plane `(u, v)` are the hit position along two in-plane axes modulo 1;
  triangle `(u, v)` are barycentric.
- The scene holds two spheres and one triangle; the plane is a tested shape the scene does not use.
- Every object reports an axis-aligned box; `Plane` reports none; the scene list tests a box before
  the object and the image stays byte-identical.

Plane and triangle hit geometry, the shared record, and the box test are correct by inspection and
hand-evaluated against the tests' numbers. No code defect was found.

## Findings and disposition

Corrected in this survey: `handoff.md` still described the B3 advancer as the next action after B3
had closed; it now names the survey. No product code changed.

Known limitations, left unchanged (no requirement is broken):

- **The list box gate is unpinned by a test.** Deleting the gate in `HittableList::hit` would leave
  all 13 tests green and the image byte-identical, because an object's own `hit` already returns
  `None` on a miss. The request of requirement 10 is implemented and reviewed, but only indirectly
  exercised by rendering. A direct test needs a probing `Hittable` and would be a fourth test in B3,
  beyond that phase's test budget (3 added, the cap); it is the only optional tightening offered
  here.
- **Some documented `Aabb` paths are unpinned.** The on-face / zero-direction NaN absorption and
  the empty-interval rejection are reasoned in the method's comment and correct by inspection, but
  the three `Aabb` tests cover only a normal hit, a beside/behind miss, and a flat box.
- **`Plane` is not in the scene.** Requirement 9 says the scene "can hold" planes; the fixed scene
  adds only a triangle, so the plane is exercised by its unit test and the trait, not through the
  list.
- **Exact-`t` ties keep the first object.** The list gates on the current nearest `t` and shapes
  reject `t >= t_max`, so a later object hitting at exactly that `t` loses. This predates B3 and is
  not reachable by the current primary rays.
- **`HitRecord`'s `point`, `front_face`, `u` and `v` keep `#[allow(dead_code)]`.** Only tests read
  them until the materials plan consumes them; the allowances should be removed when they become
  live product reads.
- **`src/main.rs`'s module doc describes PPM on standard output.** That is accurate for this branch;
  the PNG file and `--output` form belong to the output plan.

## User review

Nothing needs a user decision to keep the result correct. The box-gate test is the only item a owner
might choose to add, and it would need an explicit test-budget exception; the default is to leave
it as a known test-strength limitation of this small hobby plan.
