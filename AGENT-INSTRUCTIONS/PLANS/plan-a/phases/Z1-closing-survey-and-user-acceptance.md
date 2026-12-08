## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** A1 (`phases/done/A1-diffuse-and-metal-materials.md`), A2 (`phases/done/A2-glass.md`) and A3 (`phases/done/A3-samples-per-pixel.md`); the complete plan work at tested head `d4648c7`.
**Scope:** one read-only survey of everything this plan added or changed, its dated note in `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/`, and the user's acceptance of the findings and the rendered image. No product code, test, configuration, README or `docs/` change; nothing is fixed here.
**Gate level:** minimal. The only writes are a plan-folder findings note and the plan's own phase rows. Verification is a changed-file reread plus `git diff --check`, with the rendered-image gate as survey evidence for the user. No runtime behavior changes.
**Simplicity statement:** the survey reports findings and repairs none. It adds no test, no docs page, no telemetry, no receipt and no new command. A confirmed defect or drift from the user's decisions becomes a remediation round after the user decides; an item the release owns goes to `docs-pass.md`.

**Executor:** the plan orchestrator runs this survey; it dispatches the read-only scouts and writes the note. No phase-implementer is needed because the phase changes no product code, test or documentation.

**Current state (verified):**
- `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/` does not exist; the note is created there.
- The plan added or changed `src/material.rs` (the `Material` trait, `Lambertian`, `Metal`, `Dielectric`), `src/hittable.rs` (material on `HitRecord`, `front_face`), `src/sphere.rs` (material and face side), `src/main.rs` (bounce loop, gamma, scene, sample averaging) and `src/rng.rs` (now used for every random draw). A1 to A3 also added tests in those modules.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` names the materials in its repository map and the two product documents.
- `docs/requirements.md` items 1 to 6 cover the materials, sampling, gamma and reproducible randomness this plan implements; `README.md` describes the product.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/autonomous-decisions.md` records the settled shared hit-record shape: `front_face` and the ray-facing normal.
- `src/vec3.rs:21` carries a comment that names the geometry plan on `cross`; `AGENT-INSTRUCTIONS/PLANS/plan-a/docs-pass.md` already records it for the release. The survey reports it as out-of-scope for this plan.

**Read first (do not invent):**
- `docs/requirements.md` items 1 to 6 and 14 - the behavior the survey checks.
- `README.md` - the product overview the survey checks for accuracy.
- `src/material.rs`, `src/hittable.rs`, `src/sphere.rs`, `src/main.rs`, `src/rng.rs`, `src/vec3.rs`, `src/ray.rs`, `src/camera.rs` - the code the plan added or changed.
- `AGENT-INSTRUCTIONS/LOCAL/project.md` - the repository map and the product document names.
- `AGENT-INSTRUCTIONS/LOCAL/repo-rules-domain.md` - the hard invariants and the test/review exceptions.
- `AGENT-INSTRUCTIONS/BUILDING/REPO-RULES.md` §0, §0b and §3a - simplicity, minimal records and the test budget.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/done/A1-diffuse-and-metal-materials.md`, `A2-glass.md` and `A3-samples-per-pixel.md` - the frozen contracts the survey checks against.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/autonomous-decisions.md` - the settled shared hit-record shape.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/docs-pass.md` - the item already deferred to the release.

**Build plan:**
1. Dispatch four independent read-only `ops-scout` sessions in parallel, one per area. Give each only its area and let it read whatever context it needs:
   - `src/material.rs` and the `Material` trait: diffuse, metal and glass behavior against requirements 1 to 4; unnecessary complexity, duplication and dead code.
   - `src/hittable.rs` and `src/sphere.rs`: the material seam on the hit record, the face-side computation, and how objects get their material.
   - `src/main.rs` and `src/rng.rs`: the bounce loop, gamma, the sampling loop, the scene, and that every random value comes from the seeded generator; requirements 1, 5 and 6.
   - Tests and docs: `docs/requirements.md` and `README.md` accuracy; test bloat against REPO-RULES §3a; drift from the user's decisions, including the settled shared hit-record shape.
   Each scout returns findings with `file:line` evidence and keeps out-of-scope observations separate.
2. Dispatch one independent read-only `ops-scout` to cross-check every claim from step 1 against the current files, claim by claim. It reports each claim as confirmed, rejected or uncertain with evidence. It does not merge areas and writes nothing.
3. The orchestrator writes the dated note `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/materials-survey-2026-12-08.md` from the saved scout returns. The note holds confirmed findings, out-of-scope observations, unnecessary complexity, duplication, dead code, redundant checks or records, test bloat, stale docs, drift from the user's decisions, and a user-review list for anything that needs a user-owned decision. Every finding cites `file:line`. Rejected cross-check claims are omitted.
4. Render the final image and walk the user through the note and the image.
5. Fix nothing. Report the note and the image to the user and wait for the acceptance decision.

**Callers / wiring to update:**
- None. The survey changes no code, test, configuration or product documentation.

**Config / schema / migrations:**
- None.
- Retained records and their named consumer/owner: one findings note, read by the user to decide what to fix and by the release when it clears `docs-pass.md`. Nothing is logged, stored or hashed.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/materials-survey-2026-12-08.md` - created: the dated survey note.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/full-plan.md` - changed: the Z1 row flips to `done` after the user accepts.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/phases/done/Z1-closing-survey-and-user-acceptance.md` - created at completion: the frozen survey contract.
- Adds: nothing (no dependency, config key, migration or generated file).
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Change no product code, test, configuration, `README.md` or `docs/` page. The only writes are the findings note and the plan's own phase rows.
- Do not fix, refactor or improve anything in this phase. A confirmed defect or drift from the user's decisions goes to a remediation round after the user decides.
- Do not narrow the survey to a diff-only review. Each scout covers the whole area the plan changed.
- Do not merge the areas into one scout, skip the independent cross-check, or write the note from memory.
- Every finding cites current `file:line` evidence. A claim the cross-check rejects is omitted, never repeated as open.
- Do not propose reverting the settled shared hit-record shape without naming the decision in `autonomous-decisions.md` and the requirement it serves.
- Do not close or archive the plan, and never infer the user's acceptance from implementation or gate success.
- The findings note and every plan file are plan material. Permanent code comments and `docs/` pages never mention a plan or phase.

**Tests:**
- New/changed/deleted: none. The phase changes no product code, so no test function is added, changed or deleted.
- Fast gate (documentation-only): reread the written note and check every cited path and symbol exists; `git diff --check`.
- Conditional gates: rendered image - required, because the survey presents the plan's finished output to the user. Agent generation - not affected, not run.
- Slow gate (>2 minutes): none; the 200x100 release render at 16 samples finishes in seconds.

**Acceptance test:**
- **Executor:** user.
1. The orchestrator runs `~/.cargo/bin/cargo run --release > /tmp/opencode/z1.ppm`, then again to `/tmp/opencode/z1-repeat.ppm`, and checks `cmp` reports no difference. Until the command-line phase lands, the render writes PPM to standard output.
2. The orchestrator converts `/tmp/opencode/z1.ppm` to `/tmp/opencode/z1.png` with a one-off standard-library converter in `/tmp/opencode` and deletes it afterwards. Never commit it or add it to the repository.
3. The orchestrator inspects the image and presents it with the survey note to the user. Expected image: the matte red-brown centre sphere, the grey ground, the metal sphere on the right and the clear glass sphere on the left, with smooth silhouettes, a bright glass rim, and no white blowout or black speckles.
4. The user accepts or rejects the survey findings and the rendered image. On acceptance the phase is complete. A rejection names the finding or image defect; it is not fixed in this phase.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a (`minimal`) are satisfied.
- [ ] The findings note exists at the named path, and every finding cites current `file:line` evidence.
- [ ] Four area scouts ran in parallel and one independent cross-check confirmed, rejected or marked uncertain every claim.
- [ ] No product code, test, configuration, `README.md` or `docs/` page changed; `git diff --check` passes.
- [ ] Test budget respected (REPO-RULES §3a); the receipt reports no test function added or deleted.
- [ ] The rendered-image gate passes: two renders of the same code are byte-identical, and the image was inspected.
- [ ] The user accepted the survey findings and the rendered image.
- [ ] No plan closure or archive; the release closes the plan after the user test.
- [ ] On passing evidence: compress this file into `phases/done/Z1-closing-survey-and-user-acceptance.md` (frozen survey contract) and flip the `full-plan.md` Z1 row to `done`.
- [ ] The next row is the user-test phase `UT`; leave its row `ready` and report it, because it has no phase document, advancer or implementer.

**Exit:** the dated survey note exists with `file:line` evidence, the user has accepted the findings and the rendered image, and the plan is ready for its user test and then the release.
