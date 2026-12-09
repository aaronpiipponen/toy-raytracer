## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** B1, B2 and B3 (`phases/done/B1-face-side-and-texture-coordinates.md`,
`phases/done/B2-planes-and-triangles.md`, `phases/done/B3-bounding-boxes.md`): every geometry
behavior this plan adds is implemented and frozen.
**Scope:** one read-only closing survey of everything this plan adds or changes, then the user's
decision on its results. The plan orchestrator runs this phase itself and dispatches four independent
read-only `ops-scout` area surveys in parallel, then one independent read-only `ops-scout` cross-check
of every finding, writes the dated note under the plan's `findings/`, renders the scene once against
requirements 7 to 10, and asks the user to accept. Findings are reported and never fixed here. No
product file, test, `docs/` page, `README.md`, configuration, `Cargo.toml` or other plan changes. No
`phase-implementer` starts, because the phase writes only plan records.
**Gate level:** minimal - the phase writes only the survey note and the plan's release list, so the
minimal gate (files re-read for accuracy, named paths checked, no test change) fits the risk. The
plan row's minimal level is confirmed.
**Simplicity statement:** the survey reads code and reports. It adds no checker, lint rule, registry,
receipt, digest or test suite, and it fixes nothing. A finding outside an area's scope is reported with
the evidence at hand and is not chased. Each finding is listed once, and a finding the cross-check
rejects is recorded as rejected with its evidence, never deleted or rewritten into a different claim.

**Current state (verified):**
- `src/hittable.rs:7-42` - `HitRecord` with `t`, `point`, `normal`, `front_face`, `u`, `v` (the last
  four carry `#[allow(dead_code)]`) and `HitRecord::new(ray, t, point, outward_normal, u, v)`, which
  flips the normal against the ray and records the face side. `src/hittable.rs:44-52` - `Hittable`
  with `hit` and `bounding_box(&self) -> Option<Aabb>` (default `None`).
- `src/hittable.rs:54-82` - `HittableList` and its `hit`, which tests each object's box with the
  current nearest `t` as `t_max`. `src/hittable.rs:84-111` - its test module and the `OutOfTheWay`
  stub that panics if `hit` is reached.
- `src/sphere.rs:20-51` - `Sphere`'s `hit` (latitude and longitude `(u, v)`) and `bounding_box`.
  `src/sphere.rs:53-98` - four tests.
- `src/plane.rs:7-49` - the unbounded `Plane`, its `hit` with tangent and bitangent texture
  coordinates, and `src/plane.rs:51-73` - two tests. `mod plane;` stays `#[allow(dead_code)]` because
  the fixed scene holds no plane.
- `src/triangle.rs:8-68` - the Möller-Trumbore `Triangle` with barycentric `(u, v)` and its
  componentwise `bounding_box`, and `src/triangle.rs:70-91` - one test.
- `src/aabb.rs:1-64` - `Aabb { min, max }`, `Aabb::new(min, max)`, the slab `hit(ray, t_min, t_max)
  -> bool` with no epsilon and its zero-direction branch, and two tests.
- `src/vec3.rs:21-27` - `Vec3::cross`, used by the triangle and the plane.
- `src/main.rs:3-15` - the module list with `mod aabb;` first; `src/main.rs:38-48` - `scene()` with
  the two spheres and one triangle; `src/main.rs:51-91` - `render`, `to_byte`, `write_ppm` and `main`
  unchanged by this plan.
- `docs/requirements.md:21-30` - items 7 to 10: the face side, texture coordinates, planes and
  triangles, and bounding boxes with the scene-list test and the always-tested plane.
- `README.md` - product overview, no module list. `AGENT-INSTRUCTIONS/LOCAL/project.md:5` - the
  repository map names `aabb.rs` (axis-aligned bounding boxes).
- `src/` holds 13 `#[test]` functions: `aabb` 2, `hittable` 1, `plane` 2, `sphere` 4, `triangle` 1,
  `main` 2, `rng` 1.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/full-plan.md` - phases B1 to B3 and the scoped Z1 entry.
  `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/` does not exist yet.
- `AGENT-INSTRUCTIONS/PLANS/archive/plan-a/findings/closing-survey-2026-12-08.md` - the previous
  plan's closing survey, the base for the method and the finding classes.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANNING/PLAN-AUTHORING-SCOPING.md` §3b - the binding survey method: one
  independent read-only `ops-scout` per area in parallel, then one `ops-scout` cross-check of all
  findings, then the orchestrator writes the note.
- `AGENT-INSTRUCTIONS/PLANS/archive/plan-a/findings/closing-survey-2026-12-08.md` - the note shape
  and the finding classes to follow.
- The four area inputs: `src/hittable.rs`, `src/sphere.rs`, `src/plane.rs`, `src/triangle.rs`,
  `src/aabb.rs`, `src/vec3.rs`, `src/ray.rs`, `src/main.rs`, `src/rng.rs`.
- `docs/requirements.md` items 7 to 10 and `README.md` - what the product must do and says it does.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` and `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the repository map
  and the rendered-image gate command.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/full-plan.md` - the plan's scope, binding design rules and phase
  contracts.

**Build plan:**
1. Record the survey revisions in the working notes: run `git rev-parse HEAD` in the plan worktree for
   the survey head and use `e180476` as the base (B1's parent and the plan's starting implementation
   revision).
2. Dispatch four read-only `ops-scout` sessions in parallel, one per area. Each prompt names its area
   files, the finding classes, and the rules below, and none tells the scout to review only a diff.
   Each prompt asks for a ranked list of findings, each with `file:line` and the evidence, plus a
   short "checked and clean" list, and says that zero findings is a valid answer.
   - **Area 1, the hit record and the sphere:** `src/hittable.rs` (`HitRecord`, `HitRecord::new`),
     `src/sphere.rs`, with `src/main.rs:30-36` and the other shapes' `hit` as context. Check the
     face-side rule, the normal flipping, the latitude and longitude `(u, v)` formula, the
     `#[allow(dead_code)]` fields, and duplication between shapes.
   - **Area 2, planes and triangles:** `src/plane.rs`, `src/triangle.rs`, `src/main.rs` (module list
     and `scene()`), with `src/vec3.rs` as context. Check the Möller-Trumbore formula and its
     boundaries, the barycentric `(u, v)`, the plane's tangent and bitangent, the documented
     preconditions, the dead-code allowance, and the scene wiring.
   - **Area 3, bounding boxes and the scene list:** `src/aabb.rs`, `Hittable::bounding_box` and
     `HittableList::hit` in `src/hittable.rs`, `Sphere::bounding_box`, `Triangle::bounding_box`, with
     `src/ray.rs` and `src/vec3.rs` as context. Check the slab test, the zero-direction branch, the
     `min <= max` precondition, the skip condition against the nearest `t`, and the test stub.
   - **Area 4, tests and documentation:** every `#[cfg(test)]` module under `src/`, `Cargo.toml`,
     `docs/requirements.md` items 7 to 10, `README.md`, `AGENT-INSTRUCTIONS/LOCAL/project.md`, and
     `src/main.rs`'s output path. Check test necessity and the §3a budget, duplicate coverage, stale
     or missing documentation, repository-map accuracy, and drift from the requirements and the
     plan's decisions.
3. When all four returns are saved, dispatch one independent read-only `ops-scout` that cross-checks
   every finding together, claim by claim with evidence. Its prompt carries the saved returns and asks
   for a verdict per claim: confirmed, rejected with the evidence, or unverifiable with the reason, plus
   any correction to a claim. It adds no new area survey.
4. Render once and compare with requirements 7 to 10. Run
   `~/.cargo/bin/cargo run --release > /tmp/opencode/render-z1.ppm` at the survey head (`cargo` alone
   resolves when the toolchain is on `PATH`, as `AGENT-INSTRUCTIONS/LOCAL/gates.md` notes). Convert it
   to PNG with this standard-library-only script, run as a heredoc so it leaves no file behind:

   ```bash
   python3 - <<'PY'
   import struct, zlib

   def chunk(kind, data):
       return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

   with open("/tmp/opencode/render-z1.ppm") as ppm:
       tokens = ppm.read().split()
   assert tokens[0] == "P3"
   width, height, max_value = int(tokens[1]), int(tokens[2]), int(tokens[3])
   assert max_value == 255
   pixels = bytes(int(value) for value in tokens[4:])
   assert len(pixels) == width * height * 3
   raw = b"".join(
       b"\x00" + pixels[row * width * 3:(row + 1) * width * 3] for row in range(height)
   )
   png = (
       b"\x89PNG\r\n\x1a\n"
       + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
       + chunk(b"IDAT", zlib.compress(raw))
       + chunk(b"IEND", b"")
   )
   open("/tmp/opencode/render-z1.png", "wb").write(png)
   PY
   ```

   Open `/tmp/opencode/render-z1.png` by passing its path to the `read` tool, which displays images,
   and confirm the two spheres, the triangle beside the centre sphere, the ground and the sky.
   `sed -n '8348p' /tmp/opencode/render-z1.ppm` prints `127 91 250`. Compare each of requirements 7
   to 10 against the code and the image. Delete both images when done.
5. Create the plan's `findings/` directory (`mkdir -p
   AGENT-INSTRUCTIONS/PLANS/plan-b/findings`) and write the note
   `findings/closing-survey-2026-12-08.md`, dated 2026-12-08, with these sections, following the
   previous plan survey's shape:
   - title, date, survey head, base, method sentence, the four areas, and the cross-check totals;
   - confirmed findings, one per item, each with `file:line` and its cross-check verdict;
   - complexity, duplication, dead code, redundant records, and test bloat;
   - out-of-scope observations;
   - stale documentation;
   - drift from the user's decisions;
   - the requirements 7 to 10 and rendered-image comparison with the commands and the result;
   - a user-review list, and a remediation list that is empty when no clear defect exists.
   Service each finding exactly once. Record a rejected claim as rejected with its evidence. State in
   the note that nothing was fixed during the survey.
6. For each documentation item that waits for the release, add one line to
   `AGENT-INSTRUCTIONS/PLANS/plan-b/docs-pass.md` with its path and what is stale, and leave that
   file's `No open items.` line only when the survey finds no such item. Do not fix the item here.
7. Report the findings to the user, grouped, with a recommendation for every user-owned decision, and
   ask the user to accept the survey results. On acceptance, complete the checklist below. When the
   user asks for a fix, it becomes a remediation phase or a release item and is not made in Z1.

**Callers / wiring to update:**
- None. The phase reads source and writes plan records only, so no caller, module registration or
  config wiring changes.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: the survey note, read by the user's acceptance
  decision and by the release, one copy in `findings/`; the `docs-pass.md` lines, read by the release
  and owned by that file. Nothing else is retained.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-2026-12-08.md` - created: the dated closing survey note
- `AGENT-INSTRUCTIONS/PLANS/plan-b/docs-pass.md` - changed: one line per documentation item that waits for the release, or no change when there is none
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not change product code, a test, `docs/`, `README.md`, `Cargo.toml`, configuration or another
  plan's files. Find every defect and report it. Fix none in this phase.
- Do not add a checker, lint rule, registry, receipt, digest, generated manifest or test function.
- Dispatch exactly one cross-check after the areas. Do not give an area its own checker.
- Do not tell a scout to review only the diff, and do not restrict a scout to its own files: it reads
  the context it needs and reports an out-of-scope observation with the evidence it has.
- The `ops-scout` sessions and every other child are read-only. Only the orchestrator writes the note
  and the `docs-pass.md` lines.
- Do not run the fast gate, a test suite, a slow gate or the agent-generation gate. The phase changes
  no code, and the one render is its only run.
- Do not close or archive the plan, do not start the user test, and do not start a shadow session.
  The user test follows after the user accepts, and the release closes the plan.
- Do not add a plan or phase reference to a code comment or a `docs/` page.

**Tests:**
- No test function added, changed or deleted. The minimal gate needs no test change because no code
  changes.
- Re-read the note and every changed `docs-pass.md` line for accuracy, and check that every path they
  name exists.
- Conditional gates: the rendered-image gate runs once, because the survey compares the image with
  requirements 7 to 10: `~/.cargo/bin/cargo run --release > /tmp/opencode/render-z1.ppm`, then the
  PNG inspection in step 4. The command-line options do not exist yet. The agent-generation gate does
  not apply.
- Slow gate: none.

**Acceptance test:**
- **Executor:** user.
- The orchestrator reports the note path and its group summary, then the user checks the note:
  1. All four areas and the single cross-check are present, with the confirmed, rejected and
     unverifiable totals.
  2. Every finding names a `file:line` and carries its cross-check verdict.
  3. The requirements 7 to 10 and rendered-image comparison is present with the commands and result.
  4. No product, test, `docs/`, `README.md` or `Cargo.toml` file changed.
- The user replies with acceptance of the survey results, or names the findings to fix. Acceptance
  freezes this phase. The image inspection itself is agent work and its evidence is in the note.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied for `minimal`.
- [ ] Four independent read-only `ops-scout` area surveys ran in parallel, and each area's return is
      saved.
- [ ] One independent read-only `ops-scout` cross-checked every finding claim by claim, and its
      verdicts are in the note.
- [ ] `findings/closing-survey-2026-12-08.md` exists, is dated, and names the survey head and the base
      `e180476`.
- [ ] Every finding names a `file:line` and the evidence, and every rejected claim is recorded as
      rejected with its evidence.
- [ ] The note covers complexity, duplication, dead code, redundant records, test bloat, stale
      documentation and drift from the user's decisions.
- [ ] Requirements 7 to 10 are compared against the code and one rendered image, with the render
      command and PPM line 8348's `127 91 250` recorded.
- [ ] No finding was fixed, and no product, test, `docs/`, `README.md`, `Cargo.toml` or configuration
      file changed.
- [ ] Every documentation item that waits for the release is one line in `docs-pass.md`, or that file
      says `No open items.`
- [ ] No test function was added, changed or deleted.
- [ ] No slow gate applies, and the single rendered-image run is recorded.
- [ ] The user accepted the survey results.
- [ ] Safety commit: the plan records are committed by the workflow plugin and no code commit exists.
- [ ] On the user's acceptance, compress this file into
      `phases/done/Z1-closing-survey-and-user-acceptance.md` holding the frozen result and flip the
      `full-plan.md` row to `done`.
- [ ] Leave the `UT` row `ready` and report the user milestone: it has no phase document, advancer or
      implementer, and the release closes the plan only after explicit user authorization and the
      accepted survey and user-test report.

**Exit:** the dated survey note covers every area with a cross-check verdict, requirements 7 to 10 are
compared against one rendered image, the user accepted the results, no product file changed, and the
`UT` user-test milestone is next.
