## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** A1 (`done/A1-diffuse-and-metal-materials.md`), A2r (`done/A2r-adopt-the-face-side-hit-record.md`), A2 (`done/A2-glass.md`) and A3r (`done/A3r-samples-per-pixel-resolution.md`), and the whole plan-a diff on branch `plan-a`.
**Scope:** the binding read-only closing survey of everything plan-a added or changed, a dated survey note in the plan's `findings/` directory, and the user's acceptance of the findings and the rendered image. Nothing is fixed here. No product code, test, permanent documentation, configuration or plan-scoped text changes beyond writing the note and doing this plan's own status bookkeeping after acceptance. The branch stays interim: PPM on standard output, no command line, no progress line and no PNG writer, because the release merge resolves `src/main.rs` to `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`.
**Gate level:** minimal - the phase creates one prose note and one evidence render. It changes no product code, config, schema, migration or test.
**Simplicity statement:** the survey reports and does not fix. It runs the binding method exactly: one read-only `ops-scout` per survey area in parallel, then one independent read-only `ops-scout` cross-checking every finding, then the orchestrator writes one dated note. There is no per-area checker, no second cross-check round, no benchmark harness, no dashboard, no stored receipt or hash, no new test and no remediation inside this phase. A finding that needs a fix goes to the note and the user, and a defect needing a whole phase is named as such instead of being repaired here.

**Execution:** this phase is run by the plan orchestrator itself, not by a `phase-implementer`. The survey method makes the orchestrator the note's only writer, and the two child rounds are read-only `ops-scout` sessions, which only the orchestrator may start. Do not launch `phase_subagent`/`phase-implementer` for Z1.

**Current state (verified):**
- `git rev-parse HEAD` is `c48ec9060633eb2f3f19dc27287924dfda3b145e` on branch `plan-a`; `git status --porcelain` is empty. Plan-a's cumulative code diff is `git diff e180476..c48ec90`, which touches exactly `src/hittable.rs`, `src/main.rs`, `src/material.rs` and `src/sphere.rs`: 406 insertions, 34 deletions.
- `src/material.rs:8-12` - `pub trait Material` with `fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>`; `Lambertian` at `:14-31`, `Metal` at `:33-57`, `Dielectric` at `:59-90`; private `reflect`/`refract`/`schlick`/`random_unit_vector` at `:92-121`; five tests at `:123-225`.
- `src/hittable.rs:12-23` - `HitRecord` holds `t`, `point`, `normal`, `front_face`, `u`, `v` and `material: Rc<dyn Material>`, with `#[allow(dead_code)]` on `front_face`, `u` and `v`; `HitRecord::new` at `:25-53`; the `Hittable` trait at `:55-58`; `HittableList` and its `hit` at `:60-82`.
- `src/sphere.rs:11-25` - `Sphere` fields `center`, `radius`, `material` and `Sphere::new`; `Sphere::hit` at `:27-61`; four tests at `:63-127`.
- `src/main.rs:22-26` - `WIDTH = 200`, `HEIGHT = 100`, `SEED = 7`, `MAX_BOUNCES = 50`, `SAMPLES = 16`; `ray_colour` at `:28-47`; `sky_colour` at `:49-53`; `scene` at `:55-78`; `render(width, height, samples) -> Vec<Colour>` at `:80-99`; `to_byte` at `:101-103`; `write_ppm` at `:105-122`; `main` at `:124-127`; two tests at `:129-145`.
- `src/rng.rs:1-23` - the seeded xorshift64* `Rng` with `new`, `next_u64` and `next_f64`, and one test at `:25-37`.
- Test functions in the tree total 12: `src/main.rs` 2, `src/rng.rs` 1, `src/sphere.rs` 4, `src/material.rs` 5.
- Frozen contracts under survey: A1 added 3 test functions, deleted 1 and adapted 2; A2r added 2 and changed 4; A2 added 2; A3r added 1. `done/A3r-samples-per-pixel-resolution.md` records that A3 is satisfied by A3r.
- `docs/requirements.md:6-19` states requirements 1 to 6 (materials, bounce limit, diffuse, metal, glass, sample averaging, gamma and the seeded generator); `:43-45` states requirement 14, the four cargo checks. `README.md` is one paragraph and two commands (`cargo run > image.ppm`, `cargo test`).
- `AGENT-INSTRUCTIONS/PLANS/plan-a/docs-pass.md` holds one open release item: the `src/vec3.rs:21` comment mentions a plan. It is not fixed here.
- There is no earlier plan survey in this run to reuse as a base. The method and finding classes below come from `PLAN-AUTHORING-SCOPING.md` §3b.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/plan-a/full-plan.md` - top matter, the four binding design rules, the carry-overs and the Z1 row; the survey judges against these plus the requirements.
- `AGENT-INSTRUCTIONS/PLANNING/PLAN-AUTHORING-SCOPING.md` §3b - the binding closing-survey and survey-method rules this phase follows exactly.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/done/A1-diffuse-and-metal-materials.md`, `done/A2r-adopt-the-face-side-hit-record.md`, `done/A2-glass.md` and `done/A3r-samples-per-pixel-resolution.md` - the frozen contracts being surveyed.
- `AGENT-INSTRUCTIONS/BUILDING/REPO-RULES.md` §0, §0b and §3a - the simplicity, minimal-records and test-budget rules the survey applies.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` §2 - the three hard invariants: no dependency, seeded reproducible rendering, single-threaded with no `unsafe`.
- `docs/requirements.md` and `README.md` - the product behavior the note compares against.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the fast gate and the rendered-image gate; read only.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/docs-pass.md` - the release item that must stay open.
- `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md` - the shared design that the release merge applies to `src/main.rs`; the survey confirms the branch stays on its interim side of it.

**Survey areas (one read-only `ops-scout` each, in parallel):**

1. **Materials** - `src/material.rs` in full, the material seam in `src/main.rs` `ray_colour` and `scene`, and the five material tests. Judge requirements 1 to 4, the bounce limit in `ray_colour`, material sharing as `Rc<dyn Material>`, and domain invariants 1 and 3. Look for unnecessary complexity, duplication, dead code and checks with no reader. Leads to check rather than assume: the `1e-12` rejection bound in `random_unit_vector`, the `min(1.0)` clamps in `Dielectric`, and whether `Metal`'s absorption branch is reachable from the scene. Report out-of-scope observations with the evidence already held.
2. **Hit record and sphere** - `src/hittable.rs` and `src/sphere.rs` in full, plus how `HitRecord::new` is called from `src/sphere.rs` and the material tests. Judge the single-constructor contract, the ray-facing normal, the face side, the texture coordinates, `Rc` material cloning and the nearest-hit loop. Leads to check: whether `#[allow(dead_code)]` on `front_face` is stale because `Dielectric::scatter` reads it (`src/material.rs:74`), whether `u` and `v` have any product reader, whether the public fields and public items carry doc comments, and whether `HittableList::hit` keeps the nearest hit correctly. Report out-of-scope observations with the evidence already held.
3. **Render loop and seeded generator** - `src/main.rs` in full and `src/rng.rs` in full. Judge requirements 5, 6 and 14 where they touch this loop, and the plan's design rules: one `Rng::new(SEED)` in `render` feeds the pixel jitter and every material bounce, the pixel averages `samples` jittered rays, gamma 2 applies once in `to_byte`, the scene holds the four spheres, the module headers describe the files, and nothing is threaded or `unsafe`. Leads to check: whether the `(column + rng.next_f64()) / width` mapping keeps every sample inside its pixel cell, whether the `with_capacity` allocation and the per-pixel accumulator are the only buffers, and whether any comment mentions a plan or a phase. Report out-of-scope observations with the evidence already held.
4. **Tests and documentation** - every test function in `src/main.rs`, `src/rng.rs`, `src/sphere.rs` and `src/material.rs`; `docs/requirements.md`; `README.md`; `AGENT-INSTRUCTIONS/LOCAL/gates.md`; and `docs-pass.md`. Judge test necessity and bloat against REPO-RULES §3a: no test of private helpers, no wording or exact-vector proof beyond the public contract, no fixture that re-implements product behavior, and the plan total of 8 added test functions across four phases against the per-phase cap. Judge whether any permanent doc is stale or wrong after plan-a, whether the README commands match the interim branch, and whether the deferred `docs-pass.md` item is honestly deferred rather than forgotten. Apply the adversarial-machinery check: name the production reader for every retained field or check, and flag byte maps, before/after snapshots, parametrization matrices and assertions on a helper's own output. Report out-of-scope observations with the evidence already held.

**Build plan:**

1. Confirm the survey revision with `git rev-parse HEAD` and `git status --porcelain` in the plan-a worktree and record both in the note. The code under survey is `git diff e180476..<head>`. If HEAD differs from `c48ec90`, the note records the real head.
2. Dispatch the four `ops-scout` sessions from **Survey areas** above, one per area, in parallel, each read-only. Each prompt gives the area's files, the rules and requirements to judge, the requirement that a finding carries `file:line` evidence, that it reports out-of-scope observations without investigating beyond its area, that it may read any outside context it needs to judge its area, and that it must not be told to review only the diff. Save every return.
3. Dispatch ONE independent read-only `ops-scout` that receives all saved returns and cross-checks every finding, claim by claim, against the code and evidence, marking each confirmed or unconfirmed and why. No per-area checker and no second round.
4. Render the final evidence image through the interim branch with cargo on `~/.cargo/bin` if it is not on `PATH`:
   `~/.cargo/bin/cargo run --release > /tmp/opencode/survey-final.ppm`
   Open `/tmp/opencode/survey-final.ppm` and confirm it is 200 by 100, shows the red diffuse centre sphere, the grey diffuse ground, the metal sphere on the right and the glass sphere on the left over the sky gradient, with smooth silhouettes and horizon and no black, striped or garbled pixels. Compare the observation against requirements 1 to 6.
5. The orchestrator writes the survey note under `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/`, named `closing-survey-<YYYY-MM-DD>.md`, where the date is the day the survey runs. Write it from the saved returns and the render observation only. The note carries: the surveyed revision range and head and the clean worktree; one section per finding with severity, `file:line`, evidence and whether the cross-check confirmed it; out-of-scope observations; unnecessary complexity, duplication, dead code and redundant checks or records; test bloat against REPO-RULES §3a; stale or wrong permanent docs; drift from the plan's binding design rules and the user's decisions; the rendered-image observation against requirements 1 to 6; a confirmation that the branch keeps its interim contract and that the release merge resolves `src/main.rs` to `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`; and a user-review list for anything needing a phase of its own or a user-owned decision. No finding without a named risk or production reader.
6. Present the note and the rendered image to the user and ask for acceptance. Fix nothing: clear defects and drift go to the user from the note, and acceptance is the user's call.
7. After the user accepts: compress this file into `done/Z1-closing-survey-and-user-acceptance.md` (frozen contract only: the note path, the surveyed revision, the acceptance, and any finding the user asked to carry into the release) and flip the Z1 row in `full-plan.md` to `done` with its `Phase file` pointing at the stub. If the user does not accept, leave the row active and record the user's concerns in the note; the plan stays open. Never archive the plan here: closure belongs to the release, which also clears `docs-pass.md`.

**Callers / wiring to update:** none. No product symbol changes and no caller of `render`, `ray_colour`, `scene`, `HitRecord::new`, `Sphere::new` or `Material::scatter` is touched.

**Config / schema / migrations:**
- None.
- Retained records and their named consumer/owner: the survey note is the only artifact. Its consumer is the user's acceptance and closure decision, and its owner is the plan folder `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/`. The render goes to `/tmp/opencode/` as scratch evidence and is not retained in the repository. No receipt, digest or manifest is kept.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/closing-survey-<YYYY-MM-DD>.md` - created by the orchestrator: the dated closing-survey note.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/full-plan.md` - changed after user acceptance: the Z1 row flipped to `done` with its `Phase file` pointing at the stub.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/done/Z1-closing-survey-and-user-acceptance.md` - created after user acceptance: the frozen contract.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/Z1-closing-survey-and-user-acceptance.md` - deleted after user acceptance: compressed into the `done/` stub.
- Adds: the `findings/` directory with the dated note; no migration, generated file or configuration key.
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not change product code, tests, `README.md`, `docs/requirements.md`, `Cargo.toml`, `Cargo.lock` or `AGENT-INSTRUCTIONS/LOCAL/gates.md`. The phase is read-only apart from its own note and plan bookkeeping.
- Do not fix any finding in this phase, and do not start a remediation phase from inside it. Findings go to the note and the user.
- Do not exceed or reshape the binding survey method: exactly four area scouts in parallel, exactly one cross-checking scout, and the orchestrator as the note's only writer. No per-area checker, no extra scout, no second cross-check round, no reviewer substituted for `ops-scout`.
- Do not narrow a scout prompt to the diff only. Each scout judges its whole area and reads the context outside it that it needs, and it is not told to investigate outside its scope further.
- Do not write the note from memory or from a scout summary that was not saved. Every finding carries `file:line` evidence and the cross-check's verdict.
- Do not invent a benchmark harness, dashboard, metric, stored hash or receipt. REPO-RULES §0b applies to the note as prose.
- Do not close or archive the plan, and do not clear `docs-pass.md`. The release does that after the user accepts.
- Do not stage, commit or move plan files with Git from the worktree. They live in the workspace root and the workflow plugin commits them.
- Do not add a test function. The test budget for this phase is 0 added, 0 changed, 0 deleted.

**Tests:**
- New, changed, deleted: none. Budget: 0 added, 0 changed, 0 deleted. The survey adds no test and the note is prose.
- Fast gate: this is a documentation-only change, so no cargo gate is rerun against unchanged code. Required: every created or edited plan file re-read for accuracy, the note's `file:line` references spot-checked against the tree, and `git diff --check`.
- Conditional gates: rendered image, required - it produces the acceptance render and the requirement 1 to 6 evidence, using the exact command in build plan step 4. Agent generation: not affected.
- Slow gate (>2 minutes): none. The 200 by 100 image at 16 samples renders in well under a minute in release mode, and the survey agents run no builds or tests.

**User test (acceptance):**
- **Executor:** user - acceptance of the survey findings and the rendered result is a user-owned judgment, and the plan's move-on gate is the user accepting it.
- 1. Read the dated survey note under `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/` (the note written in build plan step 5) and check that each finding carries `file:line` evidence and a cross-check verdict.
- 2. Open `/tmp/opencode/survey-final.ppm` and confirm it is the expected 200 by 100 scene: red diffuse sphere, grey ground, metal sphere, glass sphere and sky gradient, with smooth edges.
- 3. Confirm that the note's summary matches what plan-a set out to do: diffuse, metal and glass materials, a 50-bounce limit, 16 jittered samples per pixel, gamma 2 output and one seeded generator, with requirements 1 to 6 true.
- 4. State acceptance, or list the findings that need action before closure. Acceptance completes the phase. A concern leaves the plan open for a later remediation and, if it is a user decision, stays in the note's user-review list.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (minimal) are satisfied.
- [ ] The survey revision (`git rev-parse HEAD`) and the clean worktree are recorded in the note.
- [ ] Four area `ops-scout` sessions ran in parallel over the four survey areas, and their returns were saved.
- [ ] One independent cross-checking `ops-scout` judged every finding claim by claim, and the note shows each verdict.
- [ ] The note exists under `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/` with the run date in its name, every finding carries `file:line` evidence, and it covers complexity, duplication, dead code, redundant records, test bloat, stale docs, requirement drift and the user-review list.
- [ ] The note confirms the branch keeps the interim contract and names the release-merge resolution of `src/main.rs`.
- [ ] The evidence render ran through the interim branch, the image opens at 200 by 100 as the four-sphere scene, and the observation is in the note.
- [ ] No product, test or permanent-doc file changed; `git status --porcelain` in the plan-a worktree shows nothing, and `docs-pass.md` still holds its release item.
- [ ] Test budget respected: 0 test functions added, 0 changed, 0 deleted; no cargo gate rerun on unchanged code.
- [ ] The user accepted the survey findings and the rendered result.
- [ ] On acceptance: compress this file into `done/Z1-closing-survey-and-user-acceptance.md` and flip the `full-plan.md` Z1 row to `done`.
- [ ] The plan is not archived and `docs-pass.md` is not cleared; closure waits for the release.

**Exit:** the dated survey note exists with evidence, the user has accepted the survey findings and the rendered result, and the plan is ready for the release that closes it.
