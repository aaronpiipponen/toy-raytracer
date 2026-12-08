## Phase Z1r - Closing survey and user acceptance

**Status:** active.
**Depends on:** B1 (`phases/done/B1-face-side-and-texture-coordinates.md`), B2
(`phases/done/B2-planes-and-triangles.md`) and B3 (`phases/done/B3-bounding-boxes.md`), verified at
head `345084d`, and the shared record design `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-Z1.md`.
**Scope:** the plan's one closing survey under the settled shared record design: a full read-only
survey of every area B1, B2 and B3 added or changed, a dated note in
`AGENT-INSTRUCTIONS/PLANS/plan-b/findings/`, the fixed scene rendered and compared with the
requirements, and the user's acceptance of the result. The survey confirms that the six-field record,
the ray-facing normal and the `(u, v)` shape match the plan-b half of the shared design, and reports
the `material` field and the `Copy` derive as release work. Findings go to the user and are not fixed
here. No source, test, `docs/`,
`README.md` or `Cargo.toml` change; no new test, no refactor, no remediation.
**Gate level:** minimal - the phase writes only one plan-folder note and changes no product behavior,
config, schema or test, so the minimal gate (changed-file reread, accurate paths) is the honest bar;
the rendered image is survey evidence, not a new gate.
**Simplicity statement:** this phase never fixes what it finds. Every finding, including a clear
one-line defect, goes into the note and to the user; the survey adds no test, no checker script, no
second note and no machinery.

**Current state (verified):**
- `src/aabb.rs` - `Aabb { min, max }` with `new` and the slab-test `hit`; one test in its module
  (`src/aabb.rs:56-68`). Created by B3.
- `src/hittable.rs:7-22` - `HitRecord` with `t`, `point`, `normal`, `front_face`, `u`, `v` and no
  `material` field on this branch, and `#[derive(Clone, Copy, Debug)]` at line 9;
  `src/hittable.rs:24-42` - `HitRecord::new(ray, t, point, outward_normal, u, v)` derives the face
  side and flips the normal. `src/hittable.rs:44-52` - the
  `Hittable` trait with `hit` and the `bounding_box` default `None`. `src/hittable.rs:66-82` -
  `HittableList::hit`, which tests an object's box before the object.
- `src/sphere.rs:10-19` - `Sphere { center, radius }` and `new`; `src/sphere.rs:21-52` - `hit` with
  latitude/longitude texture coordinates and `bounding_box`; five tests at `src/sphere.rs:54-107`.
- `src/plane.rs:7-52` - `Plane`, `new`, `hit` with in-plane texture coordinates, and
  `in_plane_axes`; one test at `src/plane.rs:54-69`. The plane reports no box.
- `src/triangle.rs:8-64` - `Triangle`, `new`, Möller-Trumbore `hit` with barycentric coordinates, and
  `bounding_box`; two tests at `src/triangle.rs:66-99`.
- `src/main.rs:3-14` - the module list, `mod aabb` first and `mod plane` under
  `#[allow(dead_code)]`; `src/main.rs:28-35` - `ray_colour`; `src/main.rs:37-47` - `scene` with two
  spheres and one triangle; `src/main.rs:49-90` - `render`, `to_byte`, `write_ppm`, `main`;
  `src/main.rs:92-119` - three scene tests.
- `src/vec3.rs:5-81`, `src/ray.rs:5-19`, `src/camera.rs:6-37`, `src/rng.rs:3-37` - unchanged by
  this plan and outside its scope, but read for context by the survey where it judges a plan area.
- Tests in `src/` total 13 functions: aabb 1, `main.rs` 3, plane 1, rng 1, sphere 5, triangle 2.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-Z1.md` - the settled shared design. Its target
  merged record adds `pub material: Rc<dyn Material>` as the seventh field and seventh constructor
  argument, and it is not `Copy` because that field carries an `Rc`. Plan-b keeps B1's six-field
  `Copy` record, and the survey reports the absent material field and the `Copy` derive together as
  release work, not as defects.
- Four area `ops-scout`s were dispatched before this phase was detailed, but their reports were not
  saved. No saved return exists, so step 2 re-dispatches the four areas and saves each return. No
  finding enters the note without a saved return and the cross-check.
- `docs/requirements.md:23-30` - geometry items 7 to 10, which this plan delivers;
  `docs/requirements.md:43-45` - quality item 14. `README.md:1-9` shows `cargo run > image.ppm` and
  `cargo test`. `AGENT-INSTRUCTIONS/LOCAL/project.md:5` names `aabb.rs` in the repository map.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate, the rendered-image gate and the
  agent-generation gate; the rendered-image fallback still reads `cargo run --release > ...ppm`
  because the command-line plan has not landed on this branch.
- No earlier survey note exists in this workspace, so the finding classes below are the binding ones
  in `AGENT-INSTRUCTIONS/PLANNING/PLAN-AUTHORING-SCOPING.md` §3b, and the survey has one round: the
  whole branch.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANNING/PLAN-AUTHORING-SCOPING.md` §3b - the binding "Closing survey phase"
  and "Survey method" rules this phase follows exactly.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-Z1.md` - the settled target for the merged hit
  record, shapes and scene. Area 1 checks the record against its "Target merged HitRecord" section.
- `docs/requirements.md` - whole file; the plan's target is items 7 to 10, and item 14 is the
  quality bar.
- `README.md` - whole file; its run commands and description must stay true.
- `src/hittable.rs`, `src/aabb.rs`, `src/sphere.rs`, `src/plane.rs`, `src/triangle.rs` - whole files;
  every area of this plan lives here.
- `src/main.rs` - whole file; the module list, the scene, the render path and the scene tests.
- `src/vec3.rs`, `src/ray.rs`, `src/camera.rs`, `src/rng.rs` - read as context for the survey
  judgments; the plan must not have changed them.
- `AGENT-INSTRUCTIONS/PLANS/plan-b/phases/done/B1-face-side-and-texture-coordinates.md`,
  `B2-planes-and-triangles.md`, `B3-bounding-boxes.md` - the frozen contracts the survey checks the
  code against.
- `AGENT-INSTRUCTIONS/LOCAL/project.md`, `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the repository map and
  the gate commands.

**Build plan:**
1. No code is written and no phase-implementer runs this phase. The plan's orchestrator executes it,
   because the binding survey method assigns the dispatch and the note to the orchestrator and no
   implementer or other child writes the note. Child scouts stay read-only.
2. The orchestrator dispatches one independent read-only `ops-scout` per area, the four areas below
   running in parallel, and saves each return. Each dispatch names the area and its files, says the
   scout reads whatever context outside that area it needs to judge it, and says to report an
   out-of-scope problem it notices with the evidence already in hand instead of investigating it. No
   dispatch tells a scout to report only on a diff; this is a whole-branch survey. Scouts report
   `file:line` evidence for each finding and run no tests or builds.
   - Area 1 - hit record and sphere (B1 and the shared record target): `src/hittable.rs` and
     `src/sphere.rs`; the "Target merged HitRecord" and "Target shapes" sections of the shared
     design; requirements 7 and 8 for spheres and reproducibility; the constructor, the ray-facing
     normal, the face-side derivation, the unit outward normal, the latitude/longitude coordinates,
     the `Clone, Copy, Debug` derive on the six-field record, that `u` and `v` carry `#[allow(dead_code)]`, and that `front_face` also keeps the attribute on this branch because its reader (`Dielectric`) arrives with the release. Then
     `#[allow(dead_code)]`. Confirm that the six fields, the six-argument constructor and their
     behavior match the plan-b half of the shared design. Report the missing `material` field and
     the `Copy` derive as release work, not as defects, because the release takes plan-a's non-`Copy`
     record that carries the material.
   - Area 2 - planes and triangles (B2): `src/plane.rs`, `src/triangle.rs` and the `scene`/module
     list in `src/main.rs`; requirements 8 and 9; the in-plane axes and `rem_euclid`,
     Möller-Trumbore and two-sidedness, and the triangle wired into the scene.
   - Area 3 - bounding boxes (B3): `src/aabb.rs`, the `bounding_box` method and `HittableList::hit`
     in `src/hittable.rs`, the `bounding_box` overrides in `src/sphere.rs` and `src/triangle.rs`, and
     `mod aabb` in `src/main.rs`; requirement 10; the slab test, the zero-direction and zero-extent
     cases, the cull interval and whether culling can drop a nearest hit; no hierarchy, union or
     padding.
   - Area 4 - tests, docs and drift: every `#[cfg(test)]` module in `src/`, `docs/requirements.md`,
     `README.md` and the repository map line in `AGENT-INSTRUCTIONS/LOCAL/project.md`; test count
     against REPO-RULES §3a (13 functions; is any test bloat, or is any required behavior unproven),
     stale or wrong prose, plan or phase references in code, and drift from the user's decisions, the
     done contracts or the shared design.
3. Then the orchestrator dispatches exactly ONE independent read-only `ops-scout` that cross-checks
   all saved findings together, claim by claim with evidence. There is no per-area checker.
4. The orchestrator creates the `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/` directory if it is
   absent, then writes the dated note
   `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-2026-12-08.md` from the saved returns.
   The note states the date, the survey round (the whole branch from its start), the four areas and
   their files, the one cross-check pass, and each finding under its class with `file:line` evidence:
   unnecessary complexity, duplication, dead code, redundant checks or records, test bloat, stale
   docs, and drift from the user's decisions, the done contracts or the shared design. It states that
   the six-field record, constructor and their behavior match the plan-b half of the shared design
   and that the `material` field and the `Copy` derive are release work. It lists out-of-scope
   observations separately, names a
   user-review list for any big change or user-owned decision, and states plainly that nothing was
   fixed here.
5. The orchestrator renders the fixed scene and compares it with the requirements, once:
   `cargo run --release > /tmp/opencode/render-z1r.ppm`. It exits 0; the file starts with `P3`
   followed by `200 100`; `write_ppm` emits three header lines and one pixel per line, so pixel row
   `r`, column `c` is file line `4 + r * 200 + c`; line 10044 (row 50, column 40) reads
   `127 127 255`, line 10024 (row 50, column 20) reads `192 217 255`. To view it, write this script
   outside the repository as `/tmp/opencode/ppm2png.py`, run it on the render, open the PNG, confirm
   the sphere, the ground and the triangle left of the sphere, and delete the PPM, PNG and script
   afterwards. A render failure or a different image is a finding in the note, not something fixed
   in this phase.

   ```python
   import struct, sys, zlib

   src, dst = sys.argv[1], sys.argv[2]
   data = open(src).read().split()
   assert data[0] == "P3"
   width, height = int(data[1]), int(data[2])
   values = list(map(int, data[4:]))
   raw = b"".join(
       b"\x00" + bytes(values[(y * width) * 3 : (y * width + width) * 3])
       for y in range(height)
   )

   def chunk(kind, payload):
       return (
           struct.pack(">I", len(payload))
           + kind
           + payload
           + struct.pack(">I", zlib.crc32(kind + payload) & 0xFFFFFFFF)
       )

   png = (
       b"\x89PNG\r\n\x1a\n"
       + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
       + chunk(b"IDAT", zlib.compress(raw))
       + chunk(b"IEND", b"")
   )
   open(dst, "wb").write(png)
   ```
6. The orchestrator presents the note path, a short summary of the findings and out-of-scope
   observations, the image result and the user-review list to the user, and asks the user to accept
   or name what should change. This is the phase's acceptance; nothing is fixed inside it.

**Callers / wiring to update:**
- None: the phase changes no signature, caller, route, config key or import.

**Config / schema / migrations:**
- None: no configuration key, migration, generated file or persisted record.
- Retained records and their named consumer/owner: one plan-folder note, read by the user and the
  plan orchestrator when it decides whether the plan may close. It is plan state, not product data.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-2026-12-08.md` - created: the dated survey note, findings, out-of-scope observations and user-review list. The `findings/` directory is created first when absent.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not edit any file under `src/`, `Cargo.toml`, `docs/`, `README.md` or
  `AGENT-INSTRUCTIONS/LOCAL/`; the survey reports findings and fixes none of them.
- Do not edit `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-Z1.md`; it is the authority for the
  survey's target comparison.
- Do not treat the absent `material` field or the `Copy` derive as a defect. The shared design
  reports both as release work, and the release takes plan-a's non-`Copy` record.
- Do not fix a defect found here, however small or clear; every finding goes into the note and to
  the user. Do not open remediation work in this phase.
- Do not add a test, a checker script, a second note or any survey machinery; the note is the only
  artifact.
- Do not run the survey with per-area checkers or more than one cross-check pass; the method is one
  scout per area in parallel, then exactly one cross-checking scout, then the orchestrator's note.
- Do not carry an earlier unsaved scout report into the note. Start from the saved returns of the
  four area dispatches in step 2.
- Do not tell a scout to report only on a diff, and keep `ops-scout` read-only: no edits, no test or
  build commands, no writes.
- Do not decide a user-owned question or approve a big change for the user; those go to the
  user-review list.
- Do not mark the plan closed or archived and do not touch the release; closure needs explicit user
  authorization after this phase and the later user test.
- Do not add plan or phase references in code comments; no code changes are made anyway.

**Tests:**
- New/changed/deleted: none. No behavior changes, and the phase budget is unused.
- Fast gate: no build or test gate, because no code changes. Re-read the note after writing and
  check that every path and requirement item it cites exists and says what the note claims;
  `git diff --check` in the worktree is not applicable to the note, which lives under the shared
  `AGENT-INSTRUCTIONS/` link, not the project repository.
- Conditional gates: the rendered-image gate is run once by the orchestrator as the survey's image
  evidence (step 5), not as a code gate. Agent-generation gate: none, no subagent or model file
  changes.
- Slow gate (>2 minutes): none.

**Acceptance test:**
- **Executor:** user - acceptance of the survey results and the rendered image is the user's
  decision.
- 1. The orchestrator renders `cargo run --release > /tmp/opencode/render-z1r.ppm`, confirms the
  `P3` / `200 100` header and the two named pixels (`127 127 255` at line 10044, `192 217 255` at
  line 10024), views the converted PNG if the image needs checking, and deletes the temporary
  files.
- 2. The orchestrator presents the note path
  `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/closing-survey-2026-12-08.md`, its findings grouped by
  class with `file:line` evidence, its confirmation that the six-field record matches the plan-b half
  of the shared design and that `material` and `Copy` are release work, its out-of-scope
  observations, its user-review list, and the image result. Nothing is fixed.
- 3. The user accepts the survey results and the rendered image, or names what should be changed.
  On acceptance the phase is done; on a requested change, the orchestrator records it and routes it
  as remediation outside this phase.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied.
- [ ] The binding survey method was followed exactly: four area scouts in parallel with their
  returns saved, one cross-checking scout over all findings, and the orchestrator wrote the note.
- [ ] The dated note exists in `AGENT-INSTRUCTIONS/PLANS/plan-b/findings/` and lists every finding by
  class with `file:line` evidence, its out-of-scope observations, its user-review list, the survey
  round, and the statement that nothing was fixed.
- [ ] The note confirms that the six-field `HitRecord`, the six-argument constructor and their
  behavior match the plan-b half of the shared design, and reports the `material` field and the
  `Copy` derive as release work rather than defects.
- [ ] No file under `src/`, `Cargo.toml`, `docs/`, `README.md` or `AGENT-INSTRUCTIONS/LOCAL/`
  changed in this phase, and no finding was fixed.
- [ ] The fixed scene was rendered and the image compared with the visible scene it actually contains
  (two spheres and the triangle), with the named pixel evidence, and the result is recorded in the
  note; requirements 7, 8, 9 and 10 are verified by the area scouts against the source, since the
  normal-coloured image cannot show a face side, texture coordinates, box culling or the plane the
  fixed scene does not place.
- [ ] The user accepted the survey results and the rendered image.
- [ ] No test was added, changed or deleted; the verification evidence reports 0 added, 0 changed,
  0 deleted.
- [ ] On acceptance: compress this file into
  `phases/done/Z1r-closing-survey-and-user-acceptance.md` (frozen contract only: the note path, the
  shared-record confirmation, the accepted result and the user-test handoff), flip the
  `full-plan.md` Z1r row to `done` and repoint its Phase file to the done path; leave the `Z1` row
  `not applicable` and the `UT` row `ready`, and report `UT`, because the user-test phase has no
  phase document, advancer or implementer. Do not close or archive the plan.
- [ ] Revision-bound evidence exists for the note and the image check; separate acceptance is the
  user's decision above.

**Exit:** the dated survey note exists with its findings, its shared-record confirmation and its
user-review list, the rendered image is compared with the requirements, and the user has accepted the
result; the `UT` row is `ready` and reported for the later user test.
