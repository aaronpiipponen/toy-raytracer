## Phase A2r - Align the hit record with the shared shape

**Status:** active.
**Depends on:** A1 (done at `674e544`; `phases/done/A1-diffuse-and-metal-materials.md` freezes the
material contract). Shared design: `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`.
**Scope:** `src/hittable.rs` gains `front_face`, `u` and `v` beside the existing `material`, and the
sole constructor `HitRecord::new(ray, t, point, outward_normal, u, v, material)`. `Sphere::hit`
computes (u, v) from latitude and longitude and calls it. The three material test literals in
`src/material.rs` become constructor calls. `Lambertian` and `Metal` scatter bodies do not change.
A2 (glass) is held and is re-detailed after this phase.
**Gate level:** standard - one cross-module record shape changes on this branch, with targeted tests
and the rendered image as proof. No credential, data or trust boundary is touched.
**Simplicity statement:** the phase handles only the one record and its existing callers. It adds no
material behaviour, no outward-normal field, no second constructor and no compatibility shim. A
material reading `hit.front_face` or `hit.u` arrives with A2, not here.

**Current state (verified):**
- `src/hittable.rs:11-16` - `HitRecord` carries `t`, `point`, `normal` and
  `material: Rc<dyn Material>`, with no derive. `normal` holds the outward normal today.
- `src/hittable.rs:3-7` - imports `std::rc::Rc`, `Material`, `Ray` and `Vec3` already.
- `src/sphere.rs:10-14,17` - `Sphere` carries `center`, `radius` and `material: Rc<dyn Material>`;
  `Sphere::new(center, radius, material)` stores them.
- `src/sphere.rs:44-50` - `Sphere::hit` builds the record by struct literal with
  `normal: (point - self.center) / self.radius` and `material: Rc::clone(&self.material)`.
- `src/material.rs:85-90`, `107-112`, `129-134` - the three test fixtures build `HitRecord` by struct
  literal. These are the only literals besides `Sphere::hit`.
- `src/material.rs:25-28` - `Lambertian::scatter` uses `hit.normal` and `hit.point`.
  `src/material.rs:46-54` - `Metal::scatter` reflects about `hit.normal` and absorbs when the
  scattered direction points into the surface. Both keep working through a ray-facing normal.
- `src/main.rs:34` - the render loop dispatches through `hit.material.scatter(&ray, &hit, rng)`.
  No edit there.
- `src/hittable.rs:39` - `HittableList::hit` moves the nearest record (`nearest = Some(hit)`) and
  needs no edit. The `Clone` derive in step 1 comes from the shared design.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` - the target record, the constructor
  contract and the merge rule.
- `src/hittable.rs` - the record and trait this phase changes.
- `src/sphere.rs` - the literal this phase replaces and its two tests.
- `src/material.rs` - both scatter bodies (unchanged) and the three test fixtures (changed).
- `src/vec3.rs` - `dot`, `Neg`, `Div<f64>` for the constructor and the outward normal.
- `docs/requirements.md` items 7 and 8 - front face, ray-facing normal, and sphere (u, v) from
  latitude and longitude. No doc page changes: the items already state this behaviour.

**Build plan:**

1. `src/hittable.rs`, `HitRecord` and `HitRecord::new` - replace lines 9-16 and add the constructor:

   ```rust
   /// Where a ray hit a surface: the distance along the ray, the point, a normal facing against
   /// the ray, the face side, texture coordinates (u, v), and the material of the object.
   #[derive(Clone)]
   pub struct HitRecord {
       pub t: f64,
       pub point: Vec3,
       pub normal: Vec3,
       #[allow(dead_code)]
       pub front_face: bool,
       #[allow(dead_code)]
       pub u: f64,
       #[allow(dead_code)]
       pub v: f64,
       pub material: Rc<dyn Material>,
   }

   impl HitRecord {
       /// A hit record whose normal faces against the ray, with the face side recorded.
       pub fn new(
           ray: &Ray,
           t: f64,
           point: Vec3,
           outward_normal: Vec3,
           u: f64,
           v: f64,
           material: Rc<dyn Material>,
       ) -> Self {
           let front_face = ray.direction.dot(outward_normal) < 0.0;
           let normal = if front_face {
               outward_normal
           } else {
               -outward_normal
           };
           HitRecord {
               t,
               point,
               normal,
               front_face,
               u,
               v,
               material,
           }
       }
   }
   ```

   `Clone` and not `Copy`: the `Rc` prevents `Copy`. The three `#[allow(dead_code)]` attributes cover
   `front_face`, `u` and `v` until A2 reads them.

2. `src/sphere.rs`, `Sphere::hit` - add `use std::f64::consts::PI;` beside the `Rc` import, replace
   lines 44-50, and leave the quadratic root selection untouched:

   ```rust
   let point = ray.at(t);
   let outward_normal = (point - self.center) / self.radius;
   let theta = (-outward_normal.y).acos();
   let phi = (-outward_normal.z).atan2(outward_normal.x) + PI;
   let u = phi / (2.0 * PI);
   let v = theta / PI;
   Some(HitRecord::new(
       ray,
       t,
       point,
       outward_normal,
       u,
       v,
       Rc::clone(&self.material),
   ))
   ```

3. `src/material.rs`, test fixtures only. Scatter bodies stay byte-identical. Each literal becomes a
   constructor call with `t = 1.0`, `point = Vec3::new(0.0, 0.0, -1.0)`, `u = 0.0`, `v = 0.0`:
   - `a_diffuse_material_keeps_its_albedo_and_scatters_away_from_the_surface` (line 85): constructor
     ray `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0))`, outward normal
     `Vec3::new(0.0, 0.0, 1.0)`, material `Rc::new(Lambertian::new(albedo))`. The stored normal stays
     `(0, 0, 1)` and every later assertion stands.
   - `a_metal_with_no_fuzz_reflects_about_the_normal` (line 107): the same constructor ray and
     outward normal, material `Rc::new(Metal::new(albedo, 0.0))`.
   - `a_metal_reflection_into_the_surface_is_absorbed` (line 129): the stored normal must stay
     `(0, 0, -1)`, so the outward normal is `(0, 0, -1)` and the constructor ray direction is
     `(0, 0, 1)`. That makes `front_face` true and stores the outward normal unchanged. The
     `ray_in` passed to `scatter` below the fixture stays direction `(0, 0, -1)`, so the reflection
     about `(0, 0, -1)` still points into the surface and the assertion stands.

4. `docs/` - no page changes. `docs/requirements.md` items 7 and 8 already state this behaviour for
   spheres, and `README.md` makes no claim this phase falsifies.

**Callers / wiring to update:**
- `src/sphere.rs:45-50` `Sphere::hit` - the only production literal; step 2 replaces it.
- `src/material.rs:85,107,129` - the three test literals; step 3 replaces them.
- `src/main.rs:34` - dispatch through `hit.material` is unchanged.
- `src/hittable.rs:39` - `HittableList::hit` keeps moving records; no edit there. The `Clone` derive
  in step 1 comes from the shared design.
- No other file names `HitRecord` fields. A search for `HitRecord {` after the change must return
  only the literal inside `HitRecord::new`.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: none added. `material` keeps its A1 consumer
  (the render loop dispatch at `src/main.rs:34`) and owner (the hit object, through `Sphere`).

**Touched files:**
<!-- touched-files:start -->
- `src/hittable.rs` - changed: `HitRecord` gains `front_face`, `u` and `v`, derives `Clone`, and gains the sole constructor `HitRecord::new(ray, t, point, outward_normal, u, v, material)`
- `src/sphere.rs` - changed: `Sphere::hit` computes the outward normal and (u, v) from latitude and longitude, then calls `HitRecord::new`; tests adapted and one added
- `src/material.rs` - changed: the three test fixtures call `HitRecord::new` instead of struct literals; scatter bodies unchanged
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not build a `HitRecord` by struct literal anywhere outside `HitRecord::new`, tests included.
- Do not store an outward normal beside `normal`. `normal` always faces against the ray, and
  `front_face` records the side (shared design; requirements item 7).
- Do not change `Lambertian::scatter` or `Metal::scatter`.
- Do not add `Dielectric`, glass behaviour or a scene change. That is the held A2.
- Do not add any dependency to `Cargo.toml` and do not use `unsafe` (domain invariants 1 and 3).
- Do not add plan or phase references in code comments.
- Do not touch `docs/`, `README.md` or another plan's files.

**Tests:**
- New (1 function):
  - `src/sphere.rs` `a_ray_from_inside_the_sphere_hits_the_back_face`: sphere
    `Sphere::new(Vec3::new(0.0, 0.0, -2.0), 0.5, Rc::new(Lambertian::new(Colour::new(0.8, 0.8, 0.8))))`,
    ray `Ray::new(Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.0, 0.0, 1.0))`; hit `t` about 0.5 within
    `1e-9`, `front_face` false, stored `normal == Vec3::new(0.0, 0.0, -1.0)`, and (u, v) matching the
    near-surface point: `u` about 0.25 and `v` about 0.5 within `1e-9`.
- Changed (adapted, no new functions):
  - `src/sphere.rs` `a_ray_through_the_center_hits_the_near_surface`: keep `t` about 1.5 and
    `normal == Vec3::new(0.0, 0.0, 1.0)`, and add `front_face` true, `u` about 0.25 and `v` about
    0.5 within `1e-9`, and `Rc::ptr_eq(&hit.material, &sphere.material)`.
  - `src/material.rs` all three tests: fixtures per build step 3; every assertion unchanged.
- Deleted: none.
- Fast gate: `cargo test`, then `cargo build`, `cargo clippy -- -D warnings`, `cargo fmt --check`,
  `git diff --check`.
- Conditional gates: rendered image, because `Sphere::hit` changes the stored normal on back faces
  and the render loop scatters through it. Render with
  `cargo run --release > /tmp/opencode/render-a2r.ppm` and confirm the matte centre sphere, the metal
  sphere and the sky are all present, with no black or flat region. Agent-generation gate: none.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** agent.
- Run the rendered-image command above. The 200 by 100 PPM opens, the centre pixel shows the diffuse
  sphere and the right-hand sphere shows metal, as in A1. The sphere tests prove the ray-facing
  normal, `front_face` and (u, v); this render proves the scatter path still dispatches through the
  record.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `HitRecord` carries `t`, `point`, a ray-facing `normal`, `front_face`, `u`, `v` and `material`,
  derives `Clone` and not `Copy`, and `HitRecord::new(ray, t, point, outward_normal, u, v, material)`
  is the only constructor.
- [ ] No `HitRecord` struct literal exists outside `HitRecord::new`, tests included.
- [ ] `Sphere::hit` passes the outward normal and latitude-longitude (u, v) to the constructor with
  `Rc::clone(&self.material)`.
- [ ] `Lambertian::scatter` and `Metal::scatter` are unchanged.
- [ ] Named tests pass.
- [ ] Test budget respected (REPO-RULES §3a); receipt reports 1 function added, 4 adapted
  (1 sphere, 3 material), 0 deleted. Any line counts are observations, not gates.
- [ ] Fast phase gate and the rendered-image conditional gate pass; no slow gate applies.
- [ ] No `docs/` page needed a change; `docs/requirements.md` items 7 and 8 are accurate for spheres.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists.
- [ ] On passing evidence: compress this file into
  `phases/done/A2r-align-the-hit-record-with-the-shared-shape.md` (frozen contract only) and flip the
  `full-plan.md` status row to `done`.

**Exit:** the record matches the shared design on this branch, every shape builds it through the one
constructor, diffuse and metal scatter unchanged, and all gates are green. A2 uses `hit.front_face`
and the ray-facing `hit.normal` when it is re-detailed.
