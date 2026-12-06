## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** B1, B2 and B3 (their frozen contracts in `done/`, and the whole plan-b diff from `e180476`).
**Scope:** the binding read-only closing survey of everything plan-b added or changed, a dated survey note in the plan's `findings/` directory, and the user's acceptance of the result. Nothing is fixed here. No product code, test, permanent documentation, configuration or plan-scoped text change belongs to this phase beyond writing the note and doing the plan's own status bookkeeping after acceptance.
**Gate level:** minimal - the phase writes one prose note and one evidence render; it changes no product code, config, schema, migration or test.
**Simplicity statement:** the survey reports and does not fix. It runs the binding method exactly: one read-only `ops-scout` per survey area in parallel, then one independent read-only `ops-scout` cross-checking every finding, then the orchestrator writes one dated note. There is no per-area checker, no second cross-check round, no benchmark harness, no dashboard, no stored receipt or hash, no new test and no remediation inside this phase. A finding that needs a fix goes to the note and the user, and a defect needing a whole phase is named as such instead of being repaired here.

**Execution:** this phase is run by the plan orchestrator itself, not by a `phase-implementer`. The survey method makes the orchestrator the note's only writer, and the two child rounds are read-only `ops-scout` sessions, which only the orchestrator starts. Do not launch `phase_subagent`/`phase-implementer` for Z1.

**Current state (verified):**
- `git rev-parse HEAD` is `4563d10` on branch `plan-b`; the worktree is clean. The plan's cumulative code diff is `git diff e180476..4563d10`, which touches seven files: `src/aabb.rs` (new), `src/hittable.rs`, `src/main.rs`, `src/plane.rs` (new), `src/sphere.rs`, `src/triangle.rs` (new) and `src/vec3.rs`. 358 insertions and 10 deletions. `README.md` and `docs/requirements.md` are unchanged by the plan.
- `src/hittable.rs:9-42` - `HitRecord` holds `t`, `point`, `normal`, `front_face`, `u`, `v`; `HitRecord::new(ray: &Ray, t: f64, point: Vec3, outward_normal: Vec3, u: f64, v: f64) -> Self` computes `front_face` and turns the normal against the ray. `:44-50` the `Hittable` trait with `hit` and `bounding_box(&self) -> Option<Aabb>`. `:64-85` `HittableList::hit` (limit once per object, box check, nearest record) and `HittableList::bounding_box`. `:87-121` the list test and its private `OutsideTheBox` fixture.
- `src/sphere.rs:21-52` - `Sphere::hit` with latitude and longitude (u, v) and `Sphere::bounding_box` around `center` plus and minus the radius. `:54-99` four sphere tests.
- `src/plane.rs:8-56` - `Plane { pub point: Vec3, pub normal: Vec3 }`, `Plane::new`, `u_axis`, `Plane::hit` with modulo (u, v), `Plane::bounding_box` returning `None`. `:58-76` the plane test.
- `src/triangle.rs:8-65` - `Triangle { pub a: Vec3, pub b: Vec3, pub c: Vec3 }`, `Triangle::new`, the two-sided Möller-Trumbore `hit` with barycentric (u, v), and `Triangle::bounding_box` from the three vertices. `:67-98` the two triangle tests.
- `src/aabb.rs:6-38` - `Aabb { pub min: Vec3, pub max: Vec3 }`, `Aabb::new`, and `Aabb::hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool`, a slab test with no padding and no epsilon. `:40-57` the two box tests.
- `src/main.rs:1-22` - the module list includes `mod aabb;`, with the existing `#[allow(dead_code)]` on `mod plane;` and `mod rng;`. `:27-34` `ray_colour` uses only `hit.normal`. `:36-46` `scene()` holds two spheres and one triangle with vertices `(-1.6, 0.2, -2.0)`, `(1.6, 0.2, -2.0)` and `(0.0, 1.6, -2.0)`; the plane stays out. `:48-89` `render`, `to_byte`, `write_ppm`, `main`. `:91-107` the two render tests.
- `src/vec3.rs:17-27` - `dot` and `cross`; the plan comment and the `#[allow(dead_code)]` above `cross` are gone.
- `docs/requirements.md:21-30` - requirements 7 to 10 state the face side and ray-facing normal, the texture coordinates, planes and triangles, and the bounding-box report with the plane always tested; the plan needs no wording change. `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the repository map names `aabb.rs`, `plane.rs` and `triangle.rs`.
- Frozen contracts: `done/B1-face-side-and-texture-coordinates.md`, `done/B2-planes-and-triangles.md`, `done/B3-bounding-boxes.md`, and the note-only `done/B2r-release-merge-delta.md` with `merge-resolution-plan-a-A2-plan-b-B2.md` and the shared design `PLANS/shared/plan-a-A2+plan-b-B2.md`.
- Test functions: 13 across `src/` (`aabb.rs` 2, `hittable.rs` 1, `main.rs` 2, `plane.rs` 1, `rng.rs` 1, `sphere.rs` 4, `triangle.rs` 2). The plan added 8 (B1 2, B2 3, B3 3), adapted 1 sphere test for `front_face`, and deleted none; no phase exceeded the three-function cap.
- No plan-b `findings/` directory exists yet; this survey creates it. The previous survey in this run is `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-2026-12-06.md`; it is the base for method and finding classes. Plan-b has no `docs-pass.md`.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/plan-b/full-plan.md` - top matter, the two binding design rules, the carry-overs and the Z1 row; the survey judges against these plus the requirements.
- `AGENT-INSTRUCTIONS/PLANNING/PLAN-AUTHORING-SCOPING.md` §3b - the binding closing-survey and survey-method rules this phase follows exactly.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/done/B1-face-side-and-texture-coordinates.md`, `done/B2-planes-and-triangles.md`, `done/B3-bounding-boxes.md` - the frozen contracts being surveyed.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/done/B2r-release-merge-delta.md`, `AGENT-INSTRUCTIONS/PLANS/plan-b/merge-resolution-plan-a-A2-plan-b-B2.md`, `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md` - the release-merge obligation the branch must still satisfy.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/autonomous-decisions.md` - the orchestrator reads the recorded decisions to judge drift; survey scouts never read it.
- `AGENT-INSTRUCTIONS/PLANS/plan-c/findings/closing-survey-2026-12-06.md` - the previous survey's method and finding classes.
- `AGENT-INSTRUCTIONS/BUILDING/REPO-RULES.md` §0, §0b and §3a - the simplicity, minimal-records and test-budget rules the survey applies.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` §2 - the three hard invariants (no dependency, seeded reproducible rendering, single-threaded with no `unsafe`).
- `docs/requirements.md` items 7 to 10, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md`, `AGENT-INSTRUCTIONS/LOCAL/project.md` - the product behavior, the run instructions and the repository map the note compares against.
- `src/rng.rs` - the seeded generator and its one test; the plan leaves it unchanged and it is part of the test-budget baseline.

**Survey areas (one read-only `ops-scout` each, in parallel):**

1. **Hit record and face side (B1)** - `src/hittable.rs:9-42` (`HitRecord`, `HitRecord::new`), `src/sphere.rs:21-52` (`Sphere::hit`, its (u, v)), and the sphere tests at `src/sphere.rs:54-99`. Judge requirements 7 and 8 for spheres, design rule 1 (one helper sets the normal against the ray and records the face side, and every shape builds through the constructor), and whether `point`, `front_face`, `u` and `v` are required by the requirements or are dead weight. The `#[allow(dead_code)]` on those fields is part of the frozen contract until the materials plan consumes them; treat them as required, not as dead code. Look for duplicate normal logic, a second constructor, and checks with no reader.
2. **Planes and triangles (B2)** - `src/plane.rs` and `src/triangle.rs` in full, `src/main.rs:3-13` (module list) and `src/main.rs:36-46` (`scene`), and `src/vec3.rs:17-27`. Judge requirements 8 and 9: the plane's point and normal, its modulo (u, v), the triangle's three vertices and two-sided Möller-Trumbore hit with barycentric (u, v), the one `1e-9` parallel threshold in each shape, and the scene's one triangle. Check for dead plan comments, a second intersection path, and a plane pulled into the scene.
3. **Bounding boxes (B3)** - `src/aabb.rs` in full, `src/hittable.rs:44-50` and `:64-85`, `Sphere::bounding_box` at `src/sphere.rs:48-52`, `Plane::bounding_box` at `src/plane.rs:53-56`, `Triangle::bounding_box` at `src/triangle.rs:51-65`, and the list test at `src/hittable.rs:87-121`. Judge requirement 10: every object reports a box, the list tests the box before the object, and a plane has no box and is always tested. Check that the box test has no padding, epsilon, cache or second traversal path, that the limit is computed once per object, and that no per-shape branch was added to `main.rs`. The accepted limit is that a ray starting exactly on a box face while parallel to that face is not handled; the fixed scene's camera rays have `direction.z = -1`, so this is not a defect here.
4. **Tests and documentation** - every `#[cfg(test)]` block in `src/` (including the unchanged `src/rng.rs` test), `docs/requirements.md:21-30`, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/project.md:5`, the four `done/` contracts, and the release-merge note. Judge test necessity and bloat against REPO-RULES §3a (8 new functions across three phases, each phase at or under the cap, one adapted, none deleted; no test of private helpers, exact wording or exact bodies; no quota-driven packing), whether any permanent doc is stale or wrong after plan-b, whether every code comment and test name follows the style guide and never names a plan, and whether the release-merge note still matches the branch (six-argument `HitRecord::new`, no material module). Apply the adversarial-machinery check: name the production reader for every retained field or check, and flag byte maps, before/after snapshots, parametrization matrices and assertions on a fixture's own output.

**Build plan:**

1. Confirm the survey revision with `git rev-parse HEAD` and `git status --porcelain` in the plan-b worktree; record both in the note. The code under survey is `git diff e180476..<head>`; later plan-only bookkeeping edits do not change it. If HEAD differs from `4563d10`, the note records the real head.
2. Dispatch the four `ops-scout` sessions from **Survey areas** above, one per area, in parallel, each read-only. Each prompt gives the area's files, the rules and requirements to judge, the requirement that a finding carries `file:line` evidence, that it reports out-of-scope observations without investigating beyond its area, that it may read any outside context it needs to judge its area, and that it must not be told to review only the diff. Save every return.
3. Dispatch ONE independent read-only `ops-scout` that receives all saved returns and cross-checks every finding, claim by claim, against the code and evidence, marking each confirmed or unconfirmed and why. No per-area checker and no second round.
4. Render the evidence image from the plan-b worktree. Build the release binary and run it directly so cargo's own build lines stay out of the render's output:
   ```bash
   ~/.cargo/bin/cargo build --release
   ./target/release/toy-raytracer > /tmp/opencode/plan-b-survey.ppm 2> /tmp/opencode/plan-b-survey.err
   ```
   Confirm the exit status is 0, `/tmp/opencode/plan-b-survey.err` is empty (the program writes nothing to standard error), and `/tmp/opencode/plan-b-survey.ppm` starts with `P3`, then `200 100`, then `255`, and holds exactly 200 by 100 pixel triples. Convert it to a PNG with a scratch Python standard-library script under `/tmp/opencode` (not committed), then open the PNG with the image reader. Confirm the scene shows the normal-coloured sphere over the green ground, the triangle above it, and the sky gradient. Compare the observed behavior against requirements 7 to 9.
5. The orchestrator writes the survey note under `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/`, named `closing-survey-<YYYY-MM-DD>.md`, where the date is the day the survey runs (the day this phase was detailed is 2026-12-06, so a survey that day writes `closing-survey-2026-12-06.md`). Write it from the saved returns and the render observation only. The note carries: the surveyed revision range and head and the clean worktree state; the result against requirements 7 to 10; one section per finding with severity, `file:line`, evidence and whether the cross-check confirmed it; claims the cross-check judged overstated or not defects; out-of-scope observations; unnecessary complexity, duplication, dead code and redundant checks or records; test bloat against REPO-RULES §3a; stale or wrong permanent docs; drift from the plan's binding design rules, the recorded autonomous decisions and the release-merge obligation; the rendered-image observation; and a user-review list for anything needing a phase of its own or a user-owned decision. No finding without a named risk or production reader.
6. Present the note and the rendered PNG to the user and ask for acceptance. Fix nothing: clear defects and drift go to the user from the note, and acceptance is the user's call.
7. After the user accepts: compress this file into `done/Z1-closing-survey-and-user-acceptance.md` (frozen contract only: the note path, the surveyed revision, the acceptance, and any finding the user asked to carry into the release) and flip the Z1 row in `full-plan.md` to `done` with its `Phase file` pointing at the stub. If the user does not accept, leave the row active and record the user's concerns in the note; the plan stays open. Never archive the plan here: closure belongs to the release.

**Callers / wiring to update:** none. No product symbol changes and no caller of `render`, `scene`, `ray_colour`, `HitRecord::new`, `Hittable::hit` or `Hittable::bounding_box` is touched.

**Config / schema / migrations:**
- None.
- Retained records and their named consumer/owner: the survey note is the only artifact. Its consumer is the user's acceptance and closure decision; its owner is the plan folder `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/`. The rendered PPM, its standard-error file, the converted PNG and the scratch converter live in `/tmp/opencode/` as evidence and are not retained in the repository. No receipt, digest or manifest is kept.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-<YYYY-MM-DD>.md` - created by the orchestrator: the dated closing-survey note.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/full-plan.md` - changed after user acceptance: the Z1 row flipped to `done` with its `Phase file` pointing at the stub.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/done/Z1-closing-survey-and-user-acceptance.md` - created after user acceptance: the frozen contract.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/phases/Z1-closing-survey-and-user-acceptance.md` - deleted after user acceptance: compressed into the `done/` stub.
- Adds: the `findings/` directory with the dated note; no migration, generated file or configuration key.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not change product code, tests, `README.md`, `docs/requirements.md`, `Cargo.toml`, `Cargo.lock`, `.gitignore`, `AGENT-INSTRUCTIONS/LOCAL/project.md` or `AGENT-INSTRUCTIONS/LOCAL/gates.md`. The phase is read-only apart from its own note and plan bookkeeping.
- Do not fix any finding in this phase, and do not start a remediation phase from inside it; findings go to the note and the user.
- Do not exceed or reshape the binding survey method: exactly four area scouts in parallel, exactly one cross-checking scout, and the orchestrator as the note's only writer. No per-area checker, no extra scout, no second cross-check round, no reviewer substituted for `ops-scout`.
- Do not narrow a scout prompt to the diff only; each scout judges its whole area and reads the context outside it that it needs, and it must not be told to investigate outside its scope further.
- Survey scouts never read `AGENT-INSTRUCTIONS/PLANS/plan-b/autonomous-decisions.md`; only the orchestrator uses those recorded decisions when writing the note.
- Do not write the note from memory or from a scout summary that was not saved; every finding must carry `file:line` evidence and the cross-check's verdict.
- Do not invent a benchmark harness, dashboard, metric, stored hash or receipt; REPO-RULES §0b applies to the note as prose.
- Do not close or archive the plan; the release does that after the user accepts.
- Do not stage, commit or move plan files with Git from the worktree; they live in the workspace root and the workflow plugin commits them.
- Do not add a test function; the test budget for this phase is 0 added, 0 changed, 0 deleted.

**Tests:**
- New, changed, deleted: none. Budget: 0 added, 0 changed, 0 deleted. The survey adds no test and the note is prose.
- Fast gate: this is a documentation-only change, so no cargo test or lint gate is rerun against unchanged code. Required: every created or edited plan file re-read for accuracy, the note's `file:line` references spot-checked against the tree, and `git diff --check`.
- Conditional gates: rendered image, required - it produces the acceptance render and the requirement 7 to 9 evidence, using the command in build plan step 4. Agent generation: not affected.
- Slow gate (>2 minutes): none. The 200 by 100 render finishes in well under a second in release mode, and the survey agents run no builds or tests.

**User test (acceptance):**
- **Executor:** user - acceptance of the survey findings and the rendered result is a user-owned judgment, and the plan's move-on gate is the user accepting it.
- 1. Open `/tmp/opencode/plan-b-survey.png` (the PNG produced in build plan step 4) and confirm it shows the normal-coloured sphere over the green ground, the triangle above it, and the sky gradient, matching requirements 7 to 9.
- 2. Read the dated survey note under `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/` and check that each finding carries `file:line` evidence and a cross-check verdict.
- 3. Confirm that the note's summary matches what plan-b set out to do: the face side and texture coordinates, planes and triangles, and bounding boxes, with requirements 7 to 10 true.
- 4. State acceptance, or list the findings that need action before closure. Acceptance completes the phase; a concern leaves the plan open for a later remediation and, if it is a user decision, stays in the note's user-review list.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (minimal) are satisfied.
- [ ] The survey revision (`git rev-parse HEAD`) and the clean worktree state are recorded in the note.
- [ ] Four area `ops-scout` sessions ran in parallel over the four survey areas, and their returns were saved.
- [ ] One independent cross-checking `ops-scout` judged every finding claim by claim, and the note shows each verdict.
- [ ] The note exists under `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/` with the run date in its name, every finding carries `file:line` evidence, and it covers complexity, duplication, dead code, redundant records, test bloat, stale docs, requirement drift, the release-merge obligation and the user-review list.
- [ ] The evidence render ran through the built release binary: exit status 0, empty standard error, a 200 by 100 P3 PPM with 20000 pixel triples, and the converted PNG opened and inspected; the observation is in the note.
- [ ] No product, test or permanent-doc file changed; `git status --porcelain` in the plan-b worktree shows nothing, and the plan's release-merge note still matches the branch.
- [ ] Test budget respected: 0 test functions added, 0 changed, 0 deleted; no cargo test or lint gate rerun on unchanged code.
- [ ] The user accepted the survey findings and the rendered result.
- [ ] On acceptance: compress this file into `done/Z1-closing-survey-and-user-acceptance.md` and flip the `full-plan.md` Z1 row to `done`.
- [ ] The plan is not archived; closure waits for the release.

**Exit:** the dated survey note exists with evidence, the user has accepted the survey findings and the rendered result, and the plan is ready for the release that closes it.
