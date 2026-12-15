## Phase B2r - Confirm the hit record shape

**Status:** active.
**Depends on:** B1 (done; `phases/done/B1-face-side-and-texture-coordinates.md` freezes the record and its one constructor). Shared design: `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`.
**Scope:** confirm that this branch already matches the shared design minus the material parameter,
which belongs to the release merge. No code, test or doc change is part of this phase unless the
confirmation finds a literal outside the constructor, and no such literal exists in the verified
current state below. B2 (planes and triangles) is held and is re-detailed after this phase.
**Gate level:** minimal - a confirmation with no runtime change. The fast gate still runs once as
evidence that the confirmed shape compiles and passes.
**Simplicity statement:** the phase adds no material field, no second constructor and no compatibility
shim. The material parameter arrives only at the release merge, through the shared design.

**Current state (verified):**
- `src/hittable.rs:8-20` - `HitRecord` carries `t`, `point`, `normal`, `front_face`, `u` and `v`, and
  derives `Clone, Copy, Debug`. No material exists on this branch.
- `src/hittable.rs:24` - `HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64) -> Self`
  is the one constructor. It sets `front_face` from the sign of `ray.direction.dot(outward_normal)`
  and stores the outward normal negated on a back-face hit.
- `src/hittable.rs:31-38` - the only struct literal for `HitRecord` sits inside that constructor.
- `src/sphere.rs:43` - `Sphere::hit` computes the outward normal and (u, v) from latitude and
  longitude, then calls `HitRecord::new(ray, t, point, outward_normal, u, v)`.
- `phases/B2-planes-and-triangles.md` - the held B2 detail already ends both `Plane::hit` and
  `Triangle::hit` with the same six-argument constructor call. B2 is re-detailed after this phase and
  keeps that shape.
- A search for `HitRecord` under `src/` returns only `src/hittable.rs` and `src/sphere.rs`.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` - the target shape and the merge rule.
- `src/hittable.rs` - the record, the constructor and the literal inside it.
- `src/sphere.rs` - the reference shape and its four tests.
- `phases/B2-planes-and-triangles.md` - the held detail this confirmation protects, steps 1 and 2.

**Build plan:**
1. Confirm, and change nothing:
   - Search `src/` for `HitRecord`. Every hit must be the definition, the constructor body, trait
     signatures, or the `Sphere::hit` call at `src/sphere.rs:43`. A struct literal outside
     `src/hittable.rs:31-38` is a failed confirmation: stop and report it instead of editing code in
     this phase.
   - Read the held `phases/B2-planes-and-triangles.md` steps 1 and 2. Both shapes must end with
     `HitRecord::new(ray, t, point, outward_normal, u, v)` (plane: `self.normal` for the outward
     normal and (u, v) modulo 1; triangle: the winding normal and barycentric (u, v)). No edit to
     that file belongs to this phase.
2. Run the gates under Tests and record the receipt. No commit is needed when no file changed; the
   receipt names the unchanged head.

**Callers / wiring to update:**
- None. `Sphere::hit`, `HittableList::hit` and the render loop already consume the confirmed shape.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none; hits remain in-memory values.

**Touched files:**
<!-- touched-files:start -->
- Adds: nothing. This phase changes no file.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add a `material` field or parameter to `HitRecord` on this branch. The shared design assigns
  that to the release merge.
- Do not add a second constructor, a compatibility shim, or a struct literal outside
  `HitRecord::new`.
- Do not change `normal` to an outward normal, and do not store an outward normal beside it.
- Do not edit the held B2 phase file, `docs/`, `README.md` or `Cargo.toml` in this phase.
- Do not touch another plan's files.

**Tests:**
- New: none. Changed: none. Deleted: none.
- Existing proof, run unchanged: the four tests in `src/sphere.rs`, covering the near-surface hit,
  the back-face hit from inside, (u, v) from latitude and longitude, and the miss.
- Fast gate: `cargo test`, then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`,
  `git diff --check`.
- Conditional gates: none. The render loop, a material, the camera and the output format do not
  change, and no code changes at all.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** not required. Automated phase gates prove acceptance.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] The `HitRecord` search under `src/` shows no struct literal outside `HitRecord::new` at
  `src/hittable.rs:31-38`.
- [ ] The held B2 detail steps 1 and 2 end both shapes with the six-argument `HitRecord::new` call.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 0 functions added, 0 changed,
  0 deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate passes; no conditional or slow gate applies.
- [ ] The named `docs/` pages are updated in this change, none is stale or wrong, and none refers to
  a plan. No page changes in this phase because no behaviour changes.
- [ ] Safety commit. No commit when the working tree stays clean.
- [ ] Revision-bound verification receipt exists; acceptance test has passing evidence only when
  separate acceptance was required.
- [ ] On passing evidence: compress this file into `phases/done/B2r-confirm-the-hit-record-shape.md`
  (frozen contract only) and flip the `full-plan.md` status row to `done`.

**Exit:** this branch record matches the shared design without the material parameter, B2 stays held
for re-detailing, and every gate is green.
