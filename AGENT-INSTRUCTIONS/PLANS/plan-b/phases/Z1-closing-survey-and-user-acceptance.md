## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** B1 (done), B2 (done), B3 (done).
**Scope:** the binding read-only closing survey of everything plan-b added or changed - the hit record's face side and texture coordinates, planes and triangles, and bounding boxes - against `docs/requirements.md` items 7 to 10, then the user's acceptance of the survey and the rendered result. The survey checks the whole area the plan touched, not a diff. Nothing is fixed in this phase.
**Gate level:** minimal - the phase changes no product code, test, dependency, configuration or permanent documentation; it writes one plan-folder survey note and obtains user acceptance. The rendered-image check is survey evidence, not a code gate.
**Executor:** the orchestrator runs this phase directly. It is the only role allowed to launch several `ops-scout` sessions concurrently (in the background, per `AGENT-INSTRUCTIONS/SUBAGENTS/README.md`), it writes the note, and it reports to the user. The user alone performs the acceptance in step 7.
**Simplicity statement:** one survey note and one acceptance pass. The phase deliberately does not add tests, receipts, checkers or a second review round. Findings are reported, not repaired: a clear defect goes to a remediation round, and a change needing its own phase or a user-owned decision goes to the note's user-review list. No product behaviour, box rule or docs page is touched.

**Current state (verified):**
- `src/hittable.rs:10-38` - `HitRecord { t, point, normal, front_face, u, v }` and `HitRecord::new`, which sets `front_face` from the ray direction against the outward normal and flips the normal against the ray.
- `src/hittable.rs:44-51` - `pub trait Hittable { fn hit(...) -> Option<HitRecord>; fn bounding_box(&self) -> Option<Aabb>; }`.
- `src/hittable.rs:55-64` - `HittableList { pub objects }` and `add`.
- `src/hittable.rs:65-91` - `HittableList::hit` computes `let limit = nearest.map_or(t_max, |hit| hit.t);`, skips an object whose `Some` box misses `ray` in `t_min..limit`, and `HittableList::bounding_box` returns `None`.
- `src/aabb.rs:8-45` - `Aabb { min, max }`, `Aabb::new`, and `Aabb::intersects(ray, t_min, t_max)`, the slab test with a zero-direction branch and a `near > far` miss.
- `src/sphere.rs:22-52` - `Sphere::hit` with latitude/longitude `(u, v)` at `:43-44`, and `bounding_box` from center minus and plus radius at `:48-51`.
- `src/plane.rs:25-52` - `Plane::hit` with in-plane axes and `rem_euclid(1.0)` coordinates at `:35-45`, and `bounding_box` returning `None` at `:49-51`.
- `src/triangle.rs:23-65` - `Triangle::hit` using Möller-Trumbore with barycentric `(u, v)` at `:33,38,48`, and `bounding_box` spanning the three vertices at `:51-64`.
- `src/main.rs:3-15` - the module list registers `aabb` through `vec3`; `:30-36` `ray_colour` colours a hit by its normal; `:38-49` `scene()` holds two spheres and the triangle and no plane; `:51-66` `render`; `:88-92` `main`; `:94-119` the three render tests.
- `src/vec3.rs:17-35` - `dot`, `cross`, `length` and `unit`; `src/ray.rs`, `src/camera.rs` and `src/rng.rs` are unchanged by this plan.
- `docs/requirements.md:23-30` - items 7 to 10: face side, `(u, v)`, planes and triangles, bounding boxes and the plane exception.
- `README.md:1-10` - the product description and the `cargo run > image.ppm` example, both still accurate.
- `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map names `aabb.rs`.
- Frozen contracts: `done/B1-face-side-and-texture-coordinates.md`, `done/B2-planes-and-triangles.md` and `done/B3-bounding-boxes.md`.
- Tested head: `c666275` on branch `plan-b` (B1 `be9d4f8`, B2 `125b91a..8229a30`, B3 `8229a30..c666275`), with the fast gate and the rendered-image gate green in B3's receipt.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/plan-b/full-plan.md` - the phase status table, the binding design rules and the carry-overs; the survey reports against them.
- `done/B1-face-side-and-texture-coordinates.md`, `done/B2-planes-and-triangles.md`, `done/B3-bounding-boxes.md` - the frozen contracts the survey checks against current code.
- `src/hittable.rs`, `src/aabb.rs`, `src/sphere.rs`, `src/plane.rs`, `src/triangle.rs`, `src/main.rs`, `src/vec3.rs`, `src/ray.rs`, `src/camera.rs`, `src/rng.rs` - whole files; the plan's whole touched area.
- `docs/requirements.md` - items 7 to 10 are the behaviour under survey.
- `README.md` - the product description and the example command.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - the repository map line.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the rendered-image fallback command this branch uses (`cargo run --release > <file>.ppm`).
- `AGENT-INSTRUCTIONS/SUBAGENTS/README.md` - `ops-scout` is read-only and runs no builds or tests.

**Build plan:**
1. Confirm the revision: `git rev-parse HEAD` is `c666275` (a later plan-only change may move the workspace plan files but never the code) and `git status --porcelain` is empty. If product code differs from `c666275`, stop and report the drift instead of surveying an untested tree.
2. Save the tested revision in the note. Do not rerun the fast gate, clippy, fmt, the rendered-image gate as a gate, or any other verification: B3's receipt already proves the revision, and no code changes in this phase. The single `cargo run --release` in step 6 is the survey render, not a gate rerun.
3. Dispatch four independent read-only `ops-scout` sessions concurrently, one per area below, and save each return to `/tmp/opencode/z1-area-1.md` through `z1-area-4.md`. Each scout reads whatever context outside its area it needs and reports out-of-scope observations with the evidence it has. Scouts are read-only: no edits, builds or tests.
   - Area 1 - `src/hittable.rs`: requirement 7 holds (`front_face` is set from the ray and `normal` always faces against it, for every shape through `HitRecord::new`); the record carries `(u, v)`; the trait's `bounding_box` documentation is accurate; and requirement 10's list behaviour (box test before the object, plane always tested, none box always tested). Report unnecessary complexity, duplication and dead code.
   - Area 2 - `src/plane.rs` and `src/triangle.rs`: requirements 8 and 9 hold - a plane stores a normalized normal and returns a hit and in-plane `(u, v)` modulo 1, a triangle uses Möller-Trumbore with barycentric `(u, v)`, and each outward normal is consistent; both build records only through `HitRecord::new`. Report unnecessary complexity, duplication and dead code.
   - Area 3 - `src/aabb.rs`, `src/sphere.rs` and `src/main.rs`: requirement 10 holds - each shape's box contains the whole shape, the plane reports none, the slab test handles a parallel ray and a flat box, and the list skips a missed box without changing the nearest hit; the scene, camera, render loop and normal colouring still produce the B2 image; the `#[allow(dead_code)]` on `mod rng` and `mod plane` is still honest and plan-free. Report unnecessary complexity, duplication, dead code and any redundant check.
   - Area 4 - tests and docs: every `#[cfg(test)]` module across `src/` (`src/aabb.rs`, `src/hittable.rs`, `src/sphere.rs`, `src/plane.rs`, `src/triangle.rs`, `src/main.rs` and the unchanged `src/rng.rs`) against REPO-RULES §3a - 13 test functions in total, B1 added 2, B2 added 3, B3 added 3, none over the per-phase cap and none testing private helpers or cramming independent behaviours; `docs/requirements.md` items 7 to 10 and `README.md` accurate; `AGENT-INSTRUCTIONS/LOCAL/project.md:5` accurate; no plan or phase reference in code comments, docs or README; drift from the plan's binding design rules and the three frozen contracts.
4. Dispatch one independent read-only `ops-scout` to cross-check every claim from the four returns, claim by claim, against the files and record confirmed, rejected and uncertain counts. Save it to `/tmp/opencode/z1-crosscheck.md`. A rejected or uncertain claim is listed only where the user needs to see why it was dismissed.
5. Create `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/` if it does not exist, then write `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-2026-12-06.md` from the saved returns, dated with the survey date, with these sections in this order: `Method`, `Confirmed findings`, `Out-of-scope observations`, `Unnecessary complexity, duplication and dead code`, `Redundant checks or records`, `Test bloat`, `Stale docs`, `Drift from the user's decisions`, `User-review list`, `Rendered image`, `Acceptance`. Every finding carries `file:line` evidence. The `Method` names the four areas, the cross-check and the saved return paths. Do not fix anything while writing it; a clear defect or drift goes to the user-review list, not into code.
6. Render the final scene from the tested revision once: `cargo run --release > /tmp/opencode/render-z1-final.ppm`. No code changed since B3, so the image is the B3 image; if `/tmp/opencode/render-b3-before.ppm` still exists, `cmp /tmp/opencode/render-b3-before.ppm /tmp/opencode/render-z1-final.ppm` reporting no output is extra evidence. Record the render path and size in the note's `Rendered image` section; the user makes the visual check in step 7.
7. Report the note and the rendered image to the user and ask for acceptance, naming the image path and the scene the user should see - the upper-right triangle, both normal-coloured spheres and the sky gradient, matching requirements 7 to 10. Record the user's answer and date at the end of the note's `Acceptance` section. The user is the acceptance executor; do not substitute an agent judgement for it.

**Callers / wiring to update:**
- None: this phase changes no code, test, configuration or permanent documentation. Its only writes are the plan-folder note and, on acceptance, the compression of this phase file.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: the survey note is plan working state read by the user and the release, not product data. No product record is added.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-2026-12-06.md` - created: the dated closing-survey note, every finding with `file:line` evidence
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not change product code, tests, `Cargo.toml`, `docs/`, `README.md` or `AGENT-INSTRUCTIONS/LOCAL/project.md` in this phase; the working tree stays at `c666275`.
- Do not fix anything the survey finds. A clear defect or drift goes to the note's user-review list and awaits a decision; this phase is read-only product-wise.
- Do not narrow the survey to a diff-only review, merge the four areas into fewer scouts, skip the cross-check, or write the note from memory or from this phase file instead of the saved returns.
- Do not rerun the fast gate, tests, clippy, fmt or any other verification on the unchanged revision; the only build is the single `cargo run --release` survey render in step 6, and B3's receipt is the revision evidence.
- Do not use an epsilon, widen a box, clamp `t`, or otherwise "correct" a finding in code while surveying.
- Do not write plan or phase references into code, `docs/` or `README.md`; the note itself is plan working state and may name the plan.
- Do not edit another plan's files; `AGENT-INSTRUCTIONS/` is shared by every worktree.
- Do not close or archive the plan. Closure is the release's step after the user's explicit authorization.

**Tests:**
- New/changed/deleted: none; this phase adds no test and touches no test file.
- Fast gate: none required, because no code changes. Documentation-only gate for the note: reread it for accuracy and check every path and `file:line` it names, then `git diff --check` on the worktree (which stays clean).
- Conditional gates: the rendered-image check is required as survey and acceptance evidence, run once by the orchestrator as `cargo run --release > /tmp/opencode/render-z1-final.ppm`; no code changed, so it must show the B3 scene. Agent-generation gate: none.
- Slow gate (>2 minutes): none.

**User test (acceptance):**
- **Executor:** user - acceptance of the survey findings and the rendered scene is subjective, so the user decides it.
- 1. Read `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-2026-12-06.md` and check the `Confirmed findings`, `User-review list` and `Rendered image` sections.
- 2. Open `/tmp/opencode/render-z1-final.ppm` (200 by 100, the fixed scene) and check it shows the upper-right triangle, the two normal-coloured spheres and the sky gradient, matching requirements 7 to 10 as the note describes.
- 3. Reply that the survey and image are accepted, or name the finding or image detail that is not accepted. Acceptance is recorded in the note's `Acceptance` section.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied for a `minimal` read-only survey phase.
- [ ] `findings/closing-survey-2026-12-06.md` exists with every required section, the tested revision, and `file:line` evidence for every finding.
- [ ] Four independent area scouts ran in parallel and one independent cross-check confirmed or rejected every claim; the counts and saved return paths are in `Method`.
- [ ] The note narrows nothing and fixes nothing; no product code, test, dependency or permanent documentation changed, and `git status --porcelain` is empty.
- [ ] The rendered PPM from the tested revision exists and the user viewed it; it shows the B3 scene with requirements 7 to 10 visible.
- [ ] The user accepted the survey findings and the rendered image; the acceptance and date are recorded in the note.
- [ ] Test budget respected by inspection (REPO-RULES §3a); this phase adds 0 test functions.
- [ ] Documentation-only gate from `AGENT-INSTRUCTIONS/LOCAL/gates.md` passed for the note; no other gate was rerun.
- [ ] On passing evidence: compress this file into `done/Z1-closing-survey-and-user-acceptance.md` (frozen contract only) and flip the `full-plan.md` status row to `done`; do not archive the plan.
- [ ] The plan then awaits the release, which closes it after the user's explicit authorization.

**Exit:** the dated closing-survey note exists with evidence for requirements 7 to 10, the final scene is rendered and accepted, and no product file changed.
