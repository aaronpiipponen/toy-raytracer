## Phase B3 - Bounding boxes

**Status:** active.
**Depends on:** B2 (`phases/done/B2-planes-and-triangles.md`): `Plane` and `Triangle` exist and build hits through `HitRecord::new`; B1's `HitRecord` contract.
**Scope:** an `Aabb` type with a ray test, a `bounding_box` method on the `Hittable` trait returning `Option<Aabb>`, boxes for `Sphere` and `Triangle`, none for `Plane` or the scene list, and `HittableList` testing an object's box before calling its `hit`. The rendered image stays byte-identical. No materials, command line, output format, scene contents or shape hit-geometry changes.
**Gate level:** standard - one new type, a new method on every `Hittable` implementation and the scene list's dispatch, with bounded runtime behavior and no config, schema or security surface.
**Simplicity statement:** a box the ray misses or whose interval lies outside `t_min..t_max` simply reports no box hit and the object's `hit` is not called; no epsilon tuning, sorted-axis SIMD form, box merge/union, box cache or recovery branch is added. No code is deleted; `mod plane` keeps its `#[allow(dead_code)]` because the fixed scene holds no plane.

**Current state (verified):**
- `src/hittable.rs` - `HitRecord { t, point, normal, front_face, u, v }` and `HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64) -> HitRecord`. `pub trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }`. `HittableList { pub objects: Vec<Box<dyn Hittable>> }`, `add(&mut self, object: Box<dyn Hittable>)`, and `impl Hittable for HittableList::hit` which tracks `nearest` and uses `let limit = nearest.map_or(t_max, |hit| hit.t);` before calling `object.hit(ray, t_min, limit)`.
- `src/sphere.rs` - `Sphere { pub center: Vec3, pub radius: f64 }`, `Sphere::new(center, radius)`, `impl Hittable for Sphere` with `hit`; four tests.
- `src/triangle.rs` - `Triangle { pub a: Vec3, pub b: Vec3, pub c: Vec3 }`, `Triangle::new(a, b, c)`, `impl Hittable for Triangle` with the Möller-Trumbore `hit`; one test.
- `src/plane.rs` - `Plane { pub point: Vec3, pub normal: Vec3 }`, `Plane::new(point, normal)` (normalizes), `texture_axes`, `impl Hittable for Plane` with `hit`; one test.
- `src/ray.rs` - `Ray { pub origin: Vec3, pub direction: Vec3 }`, `Ray::new`, `Ray::at(t)`; `direction` is not normalized.
- `src/vec3.rs` - `Vec3 { pub x, y, z: f64 }`, `Vec3::new`, `dot`, `cross`, `length`, `unit`, `Add`, `Sub`, `Neg`, `Mul<f64>`, `Mul<Vec3>`, `Div<f64>`. Component `f64::min`/`f64::max` are standard library methods; no `Vec3` min/max helper exists.
- `src/main.rs` - module list on lines 3-14, with `// The fixed scene places no plane; the shape's tests cover it.` on line 5 above `#[allow(dead_code)] mod plane;`. `scene()` returns the two spheres and the triangle; `render`, `ray_colour`, `write_ppm` and the `tests` module are unchanged by this phase.
- `src/camera.rs` - viewport height 2 at `z = -1`; every ray's direction has `z = -1`, while `x` and `y` can be zero for an axis-parallel ray.
- `docs/requirements.md` item 10 already states the bounding-box behavior; no docs page changes.
- `Cargo.toml` has no dependency.

**Read first (do not invent):**
- `src/hittable.rs` - the exact `Hittable` trait, the `HittableList::hit` loop and its `limit`, which is the only caller of shape `hit` methods.
- `src/ray.rs` - `Ray` fields are public and `direction` is not normalized.
- `src/vec3.rs` - `Vec3` fields are public and `Sub`/`Add` exist; use them, do not add a component-wise min/max helper.
- `src/sphere.rs`, `src/triangle.rs`, `src/plane.rs` - the three shape impls that gain `bounding_box`.
- `src/main.rs` - the module list and the line-5 comment the carry-over rewrites.
- `docs/requirements.md` item 10 - the exact behavior this phase implements.

**Build plan:**
1. Before any edit, at the B2 head, save the comparison image for the acceptance test: `cargo run --release > /tmp/opencode/render-before.ppm`.
2. `src/aabb.rs` (create) - module doc `//! Axis-aligned bounding boxes.` and the imports `use crate::ray::Ray;` and `use crate::vec3::Vec3;`; `#[derive(Clone, Copy, Debug)] pub struct Aabb { pub min: Vec3, pub max: Vec3 }`; `impl Aabb { pub fn new(min: Vec3, max: Vec3) -> Self { Aabb { min, max } } }`.
3. `src/aabb.rs`, `impl Aabb`, add `pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool` - the slab test over the three axes:
   - `let mut t_near = t_min; let mut t_far = t_max;`
   - iterate `[(ray.origin.x, ray.direction.x, self.min.x, self.max.x), (ray.origin.y, ray.direction.y, self.min.y, self.max.y), (ray.origin.z, ray.direction.z, self.min.z, self.max.z)]`;
   - per axis: `let inverse = 1.0 / direction;` then `let mut t0 = (min - origin) * inverse; let mut t1 = (max - origin) * inverse;` then `if inverse < 0.0 { std::mem::swap(&mut t0, &mut t1); }` then `t_near = t_near.max(t0); t_far = t_far.min(t1);` and `if t_near > t_far { return false; }`;
   - after the three axes, `true`.
   Document on the method that `direction` may have zero components, `1.0 / 0.0` is infinite, and `f64::max`/`min` return the other operand for a `NaN` bound, so an origin exactly on a face with a zero direction on that axis stays inside the slab and the test never rejects a ray that can hit. The rejection comparison is strict `>` so a box with zero extent on an axis, such as a triangle whose three vertices share one plane coordinate, still accepts a ray that reaches it: on that axis `t0 == t1`, and `>=` would reject every ray. An empty input interval still returns `false` because `t_near` cannot drop below `t_min` and `t_far` cannot rise above `t_max`; do not add a separate check for it.
4. `src/hittable.rs` - add `use crate::aabb::Aabb;` beside the existing imports and add to the trait `/// The box around the object, or `None` when it has no finite box.` followed by `fn bounding_box(&self) -> Option<Aabb>;` (no default body, so each implementation decides).
5. `src/hittable.rs`, `impl Hittable for HittableList` - keep `hit`'s nearest-hit logic and insert the box gate before the object call:
   - `if let Some(bounding_box) = object.bounding_box() { if !bounding_box.hit(ray, t_min, limit) { continue; } }`
   - then the existing `if let Some(hit) = object.hit(ray, t_min, limit) { nearest = Some(hit); }`.
   Add `fn bounding_box(&self) -> Option<Aabb> { None }` with the doc comment `/// A scene is tested as a whole, so it has no bounding box.`; the list's own box has no caller and is not computed.
6. `src/sphere.rs` - add `use crate::aabb::Aabb;` and in `impl Hittable for Sphere` add `fn bounding_box(&self) -> Option<Aabb>` returning `Some(Aabb::new(self.center - Vec3::new(self.radius, self.radius, self.radius), self.center + Vec3::new(self.radius, self.radius, self.radius)))`.
7. `src/triangle.rs` - add `use crate::aabb::Aabb;` and in `impl Hittable for Triangle` add `fn bounding_box(&self) -> Option<Aabb>`:
   - `let min = Vec3::new(self.a.x.min(self.b.x).min(self.c.x), self.a.y.min(self.b.y).min(self.c.y), self.a.z.min(self.b.z).min(self.c.z));`
   - `let max = Vec3::new(self.a.x.max(self.b.x).max(self.c.x), self.a.y.max(self.b.y).max(self.c.y), self.a.z.max(self.b.z).max(self.c.z));`
   - `Some(Aabb::new(min, max))`.
8. `src/plane.rs` - add `use crate::aabb::Aabb;` and in `impl Hittable for Plane` add `fn bounding_box(&self) -> Option<Aabb> { None }`; an infinite plane is always tested.
9. `src/main.rs` - add `mod aabb;` as the first entry of the alphabetical module list on line 3, before `mod camera;`. Rewrite the line-5 comment to `// The fixed scene contains no plane.` (the carry-over from B2: no semicolon, no mention of tests). No `use` for `Aabb` is needed because no scene code names the type.
10. Tests - the three functions under **Tests**.
11. Docs - none; `docs/requirements.md` item 10 already states this behavior and stays accurate. `README.md` is unchanged.

**Callers / wiring to update:**
- `src/hittable.rs::Hittable` - new required method; every impl below must provide it or the crate stops compiling: `HittableList`, `Sphere`, `Triangle`, `Plane`.
- `src/hittable.rs::HittableList::hit` - the only scene dispatch; it gains the box gate and keeps `t_min`, `limit` and the nearest-hit update unchanged.
- `src/main.rs` - declares `mod aabb;` and rewrites the `mod plane` comment.
- `src/sphere.rs`, `src/triangle.rs`, `src/plane.rs` - each gains the trait method and its `use crate::aabb::Aabb;`.
- No other caller of `HitRecord`, `Hittable`, `Sphere`, `Triangle`, `Plane` or `HittableList` changes. `ray_colour`, `render`, `Camera`, `write_ppm` and `scene()` are unchanged.

**Config / schema / migrations:**
- None. `Cargo.toml` gains no dependency.
- Retained records and their named consumer/owner: none added. `Aabb` is a value passed to the one caller that tests it, `HittableList::hit`; it is not stored anywhere.

**Touched files:**
<!-- touched-files:start -->
- `src/aabb.rs` - created: the `Aabb` type, its constructor and the slab `hit` test, plus three unit tests.
- `src/hittable.rs` - changed: imports `Aabb`, adds the required `bounding_box` method to `Hittable`, implements it for `HittableList` and gates each object call on its box.
- `src/sphere.rs` - changed: imports `Aabb` and implements `bounding_box` around the center and radius.
- `src/triangle.rs` - changed: imports `Aabb` and implements `bounding_box` around the three vertices.
- `src/plane.rs` - changed: imports `Aabb` and implements `bounding_box` as `None`.
- `src/main.rs` - changed: declares `mod aabb;` and rewrites the `mod plane` comment (B2 carry-over).
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not add a dependency to `Cargo.toml` (domain invariant 1); the slab test uses only the standard library and `Vec3`.
- Do not change any shape's `hit` geometry, `HitRecord`, `HitRecord::new`, `scene()`, `ray_colour`, `Camera`, `render`, `write_ppm` or `src/rng.rs`; the box only gates calls, so the rendered image must stay byte-identical.
- Do not give `Plane` or `HittableList` a box and do not introduce a box union, merge, default trait body, cache, epsilon or a `Vec3` min/max helper.
- Do not add a second scene dispatch or bypass the box gate by calling `objects` directly.
- Do not add randomness (domain invariant 2), threads or `unsafe`; do not change render dimensions.
- Do not leave a plan reference, history or phase id in a code comment; the `src/main.rs` line-5 comment rewrite is the only comment correction in scope.
- Do not delete or weaken an existing test; do not add more than the three tests below.

**Tests:**
- New/changed/deleted: `src/aabb.rs` - `a_ray_hits_the_box`: `Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0))` and ray `Ray::new(Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 0.0, -1.0))`; assert `box_.hit(&ray, 0.001, f64::INFINITY)`.
- New/changed/deleted: `src/aabb.rs` - `a_ray_beside_the_box_misses`: the same box; assert `!box_.hit(&Ray::new(Vec3::new(2.0, 0.0, 2.0), Vec3::new(0.0, 0.0, -1.0)), 0.001, f64::INFINITY)` (outside the x slab) and `!box_.hit(&Ray::new(Vec3::new(0.0, 0.0, 2.0), Vec3::new(0.0, 0.0, 1.0)), 0.001, f64::INFINITY)` (the box is behind the ray).
- New/changed/deleted: `src/aabb.rs` - `a_ray_hits_a_flat_box`: `Aabb::new(Vec3::new(-1.0, -1.0, -2.0), Vec3::new(1.0, 1.0, -2.0))` (zero extent on z, like the scene's triangle) and ray `Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0))`; assert `box_.hit(&ray, 0.001, f64::INFINITY)`.
- Deleted tests: none. The existing sphere, plane, triangle and render tests stay and must still pass; together with the byte-identical acceptance image they prove no real hit is skipped.
- Fast gate: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `git diff --check`.
- Conditional gates: rendered image, because the scene list and every shape's dispatch path changed. Run `cargo run --release > /tmp/opencode/render-after.ppm` (the command-line phase has not landed yet) and compare it to the saved before image.
- Slow gate: none.

**Acceptance test:**
- **Executor:** agent.
- Build plan step 1 saved `/tmp/opencode/render-before.ppm` from the B2 head before any edit.
- After implementation run `cargo run --release > /tmp/opencode/render-after.ppm`.
- `cmp /tmp/opencode/render-before.ppm /tmp/opencode/render-after.ppm` prints nothing and exits 0, so the image is byte-identical and box gating skipped no hit.
- `file /tmp/opencode/render-after.ppm` reports a Netpbm image and `head -n 2 /tmp/opencode/render-after.ppm` shows `P3` then `200 100`.
- Done when `cmp` is silent and the fast gate passes.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] `Aabb::hit` tests the three slabs and returns `false` for a ray outside the box or with an empty `t` interval; a box with zero extent on one axis still accepts a ray that reaches it; `HittableList::hit` calls an object's `hit` only when its box is absent or hit.
- [ ] `Sphere`, `Triangle` and `HittableList` implement `bounding_box`; `Plane` returns `None`; no box union, cache or default trait body exists.
- [ ] The rendered image is byte-identical to the B2 image; `scene()`, every `hit` body, `HitRecord`, `ray_colour`, `Camera`, `render` and the output are unchanged.
- [ ] The `src/main.rs` line-5 comment reads `// The fixed scene contains no plane.` and no code comment names a plan or a phase.
- [ ] Named tests pass; test budget respected (three new functions, none deleted; receipt reports functions added/deleted).
- [ ] Fast phase gate and the rendered-image conditional gate from `AGENT-INSTRUCTIONS/LOCAL/gates.md` pass.
- [ ] `Cargo.toml` still has no dependency; no `unsafe`; rendering stays single-threaded and deterministic.
- [ ] No `docs/` page is stale: `docs/requirements.md` item 10 already states plane and triangle bounds, and no page changes.
- [ ] Safety commit.
- [ ] Revision-bound verification receipt exists; acceptance test has passing evidence.
- [ ] On passing evidence: compress this file into `phases/done/B3-bounding-boxes.md` (frozen contract only) and flip the `full-plan.md` status row to `done`.
- [ ] The next row is the closing survey, which is never detailed: leave `SV` as the next ready row and report it.

**Exit:** every shape reports its box, an infinite plane reports none, and the scene list skips an object whose box the ray misses while the rendered image stays byte-identical; gates green.
