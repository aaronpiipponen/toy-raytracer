## Phase Z1 - Closing survey and user acceptance

**Status:** active.
**Depends on:** A1 (`done/A1-diffuse-and-metal-materials.md`), A2 (`done/A2-glass.md`) and A3
(`done/A3-samples-per-pixel.md`): the `Material` trait, `Lambertian`, `Metal`, `Dielectric`,
`HitRecord`, `Sphere`, `ray_colour`, `to_byte` gamma 2, the single `Rng` in `render`, the
`render(width, height, samples)` signature, `SAMPLES = 16`, and the four-sphere scene in
`src/main.rs`.
**Scope:** a read-only survey of everything this plan added or changed, a dated findings note, the
report to the user, and the user's acceptance of the rendered image. No product code, tests,
documentation or configuration change.
**Gate level:** minimal - the only artifact written is a plan-folder findings note; the final
render is read-only evidence for the user's acceptance.
**Simplicity statement:** This phase fixes nothing. Every confirmed defect or drift is reported and
left for a remediation round or a user-owned decision; no finding is patched here, no extra scout
pass is added, and findings that claim a fix is needed are evidence for the note, not work.

**Current state (verified):**
- `src/material.rs` - `trait Material { fn scatter(&self, ray_in: &Ray, hit: &HitRecord, rng: &mut Rng) -> Option<(Colour, Ray)>; }`, `Lambertian { albedo }`, `Metal { albedo, fuzz }`, `Dielectric { refractive_index }`, private `reflect`, `refract`, `schlick` and `random_unit_vector`; five tests cover diffuse, metal and glass scattering.
- `src/hittable.rs` - `HitRecord { t, point, normal, material: Rc<dyn Material> }`, `trait Hittable { fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>; }`, `HittableList { objects }` with `add`.
- `src/sphere.rs` - `Sphere { center, radius, material: Rc<dyn Material> }`, `Sphere::new`, its `Hittable::hit` that writes the outward normal and clones the material onto the record; two tests.
- `src/main.rs` - `WIDTH = 200`, `HEIGHT = 100`, `SEED = 7`, `MAX_BOUNCES = 50`, `SAMPLES = 16`; `ray_colour`, `sky_colour`, `scene()` with two `Lambertian` spheres, one `Metal` sphere and one `Dielectric::new(1.5)` sphere; `render(width, height, samples)` averaging jittered samples from one `Rng::new(SEED)`; `to_byte` gamma 2; `write_ppm`; `main`; three tests.
- `src/rng.rs` - `Rng` (xorshift64*), `new(seed)`, `next_u64`, `next_f64` in 0..1; one test.
- `docs/requirements.md` - requirements 1 to 6 are the material, sampling and reproducibility contract this plan covers; 7 to 13 belong to other plans.
- `README.md` - describes the one fixed scene and `cargo run`.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the documentation-only gate and the rendered-image conditional gate; the PPM form is used until the command-line phase lands.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/` does not exist yet; step 3 creates it with the note.

**Read first (do not invent):**
- `AGENT-INSTRUCTIONS/PLANS/plan-a/full-plan.md` - the binding design rules, the scoped areas to survey and the five original TODOs; this phase's method is fixed there.
- `AGENT-INSTRUCTIONS/PLANS/plan-a/done/A1-diffuse-and-metal-materials.md`, `done/A2-glass.md` and `done/A3-samples-per-pixel.md` - the frozen contracts the survey checks against.
- `docs/requirements.md` - requirements 1 to 6 are the contract; 7 to 13 are out of scope and are recorded only as out-of-scope observations.
- `README.md` - the product overview the docs check re-reads.
- `src/material.rs`, `src/hittable.rs`, `src/sphere.rs`, `src/main.rs`, `src/rng.rs`, `src/camera.rs`, `src/ray.rs`, `src/vec3.rs` - the whole area this plan changed; each scout reads its own area plus whatever context outside it it needs.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` - the documentation-only gate and the rendered-image command.
- `AGENT-INSTRUCTIONS/SUBAGENTS/README.md` - the `ops-scout` contract: read-only, never edits or runs builds, reports `file:line` evidence.

**Build plan:**
1. **Dispatch the four area scouts in parallel.** Launch four independent read-only `ops-scout` sessions concurrently, one per area below, each with the listed read list and question. Each scout must read the whole area, not only a diff; may read context outside its area; must not edit, run tests, run builds or write files; and must return a list of findings, each with `file:line`, the claim, the evidence, a category (`defect`, `complexity`, `duplication`, `dead code`, `redundant check or record`, `test bloat`, `stale doc`, `drift from the user's decisions`, `out-of-scope observation`), a severity, and why it matters. Zero findings is a valid return. Save each return verbatim to `/tmp/opencode/z1-area-<n>.md`.
   - **Area 1 - materials:** read `src/material.rs`, plus `src/hittable.rs`, `src/ray.rs`, `src/rng.rs`, `src/vec3.rs` and `docs/requirements.md` items 1 to 4 for context. Question: do `Lambertian`, `Metal` and `Dielectric` match requirements 1 to 4 (diffuse random direction and albedo; metal reflection with fuzz and absorption into the surface; glass Snell, total internal reflection and Schlick, no attenuation), and is there unnecessary complexity, duplication or dead code in the trait or its implementations?
   - **Area 2 - hit record and objects:** read `src/hittable.rs`, `src/sphere.rs`, the `scene()` function in `src/main.rs` and the `Material` trait in `src/material.rs`. Question: does `HitRecord` carry the hit object's `Rc<dyn Material>`, does every object get its material through `Sphere::new`, and is the seam clean, with no duplicated or dead wiring?
   - **Area 3 - render and randomness:** read `src/main.rs`, `src/rng.rs` and `src/camera.rs`. Question: are the bounce loop, gamma, sampling loop and scene correct for requirements 1, 5 and 6, and does every random value come from the single seeded generator created in `render` with no second stream?
   - **Area 4 - tests, docs and decisions:** read `docs/requirements.md`, `README.md`, every `#[cfg(test)]` module in `src/`, `done/A1-diffuse-and-metal-materials.md`, `done/A2-glass.md`, `done/A3-samples-per-pixel.md` and the binding design rules in `full-plan.md`. Question: are `docs/requirements.md` and `README.md` accurate, is the test set within REPO-RULES §3a without bloat or duplicate coverage, and does any behavior or wording drift from the user's settled decisions? Do not read `autonomous-decisions.md`.
2. **Cross-check every claim.** After all four returns are saved, launch one independent read-only `ops-scout` with the four return files, `docs/requirements.md`, the `done/` contracts and read access to the whole `src/` tree. Instruct it to verify each claim against the actual files and label it `CONFIRMED`, `REJECTED` or `UNCERTAIN`, with the `file:line` evidence and a one-line reason; it must not add new scope, edit anything or run builds. Save its return to `/tmp/opencode/z1-crosscheck.md`.
3. **Write the note.** Create `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/closing-survey-2026-12-06.md` from the saved returns. Its sections are: `Method` (date, the tested commit `829acaa`, the four area scouts and the cross-check), `Confirmed findings`, `Out-of-scope observations`, `Unnecessary complexity, duplication and dead code`, `Redundant checks or records`, `Test bloat`, `Stale docs`, `Drift from the user's decisions`, `User-review list`, and `Rendered image` (the path from step 5). Record each claim with `file:line`, the evidence and its category, taking only `CONFIRMED` claims as findings; list a `REJECTED` or `UNCERTAIN` claim only where the user needs to see why it was dismissed. State plainly in `Method` that nothing was fixed.
4. **Report to the user.** Present the note path and its confirmed findings and user-review list. Fix nothing: a clear defect or drift from the user's decisions goes to a remediation round, and a change that needs its own phase or a user-owned decision goes on the note's user-review list.
5. **Render the final scene and walk the user through it.** From the `plan-a` worktree run `~/.cargo/bin/cargo run --release > /tmp/opencode/z1-render.ppm`, convert the PPM to `/tmp/opencode/z1-render.png` with a throwaway standard-library Python/zlib snippet kept out of the repository, and open the PNG with the Read tool. Walk the user through requirements 1 to 6 against that image and ask for acceptance. Do not close or archive the plan; the user's acceptance is the move-on gate and closure is a separate explicit user authorization.

**Callers / wiring to update:**
- None. No product code, test, documentation or configuration file changes; the only written artifact is the plan-folder findings note, whose readers are the user and the plan's close decision.

**Config / schema / migrations:**
- None. No config key, schema, migration or dependency changes.
- Retained records and their named consumer/owner: one plan-folder findings note, read by the user and the plan's close decision; it is a plan artifact, not a product store, and it holds no secret or private data.

**Touched files:**
<!-- touched-files:start -->
- `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/closing-survey-2026-12-06.md` - created: dated closing-survey note with confirmed findings, out-of-scope observations and the user-review list.
- Adds: nothing
<!-- touched-files:end -->

**Rules / MUST NOT:**
- Do not change product code, tests, documentation, `Cargo.toml` or configuration; the survey is read-only and the note is the only write.
- Do not narrow a scout to a diff-only review; each covers the whole area this plan changed.
- Never show a scout `autonomous-decisions.md`; it is orchestrator-only, and the orchestrator passes only settled, concrete context.
- Do not record a claim as a finding unless the cross-check confirmed it; keep an unconfirmed claim only where the note explains why it was dismissed.
- Do not fix, patch or remediate any finding in this phase.
- Do not close or archive the plan; closure needs the user's explicit authorization after accepting the survey and the image.
- Do not add a dependency, use the network, or write plan/phase references into code or docs.

**Tests:**
- New/changed/deleted: none. The survey changes no behavior and adds no test.
- Fast gate: documentation-only gate - re-read the note for accuracy, then `git diff --check` in the `plan-a` worktree. The note lives in the shared plan folder outside the worktree's tracked tree, so the worktree shows no product change.
- Conditional gates: rendered-image gate required - it is the survey evidence and the user's acceptance image. Run `~/.cargo/bin/cargo run --release > /tmp/opencode/z1-render.ppm` and view the converted PNG. Not a slow gate: 200 by 100 at 16 samples stays well under two minutes.
- Slow gate (>2 minutes): none.

**User test (acceptance):**
- **Executor:** user - acceptance of the survey findings and the rendered image is the plan's move-on gate and rests on subjective image judgment the agent cannot settle for the user.
- 1. The orchestrator gives the user the note path and opens `/tmp/opencode/z1-render.png`.
- 2. The user confirms the image shows requirements 1 to 6: a matte red sphere with diffuse shading, a matte ground, a metal sphere with a blurred reflection, a glass sphere that visibly refracts the horizon and the neighbouring sphere, smooth sphere and glass-rim edges without single-sample speckle, and the same composition as the earlier renders.
- 3. The user accepts or rejects the survey findings in the note; on acceptance the plan's move-on gate is met. On a defect or drift the orchestrator records it and does not close the plan.
- 4. Record the acceptance result and its date at the end of the note.

**Completion checklist (gate):**
- [ ] Gate level requirements from `PLAN-PHASE-DETAILING.md` §3a are satisfied for a minimal phase: changed note re-read for accuracy, and the rendered-image conditional gate ran.
- [ ] The four area `ops-scout` returns and the cross-check return were saved and are reflected in the note.
- [ ] The note exists at `findings/closing-survey-2026-12-06.md` with every required section, `file:line` evidence, only confirmed findings, and an explicit statement that nothing was fixed.
- [ ] No product code, test, documentation, dependency or configuration file changed.
- [ ] The final scene was rendered, the PNG opened, and the user's acceptance or rejection is recorded.
- [ ] Test budget respected (REPO-RULES §3a): zero new test functions; receipt reports functions added/deleted.
- [ ] No slow gate applies.
- [ ] No product safety commit is needed; confirm the worktree has no product change and the note lives in the plan folder the workflow plugin commits.
- [ ] Revision-bound verification receipt exists; user test has passing evidence only when the user accepts.
- [ ] Do not close or archive the plan; closure requires separate, explicit user authorization.
- [ ] On user acceptance: compress this file into `done/Z1-closing-survey-and-user-acceptance.md` (frozen contract only) and flip the `full-plan.md` status row to `done`, then stop for the user's closure decision.

**Exit:** the dated survey note records the confirmed findings and out-of-scope observations with nothing fixed, and the user has accepted the rendered scene and the survey findings; the plan is not archived.
