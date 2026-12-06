## Phase Z1 - Closing survey and user acceptance [DONE]

Frozen contracts later phases and the release depend on:

- The closing survey note is `findings/closing-survey-2026-12-06.md`, taken at tested commit
  `829acaa` on branch `plan-a` (A1 `94bb285`, A2 `5b7b81e`, A3 `829acaa`). It holds the `Method`,
  `Confirmed findings`, `Out-of-scope observations`, `Unnecessary complexity, duplication and dead
  code`, `Redundant checks or records`, `Test bloat`, `Stale docs`, `Drift from the user's
  decisions`, `User-review list`, `Rendered image` and `Acceptance` sections.
- Evidence: four read-only area scouts over the whole area the plan changed (materials; hit record
  and objects; render and randomness; tests, docs and decisions) and one read-only cross-check scout.
  28 claims confirmed, 0 rejected, 0 uncertain; a `REJECTED` or `UNCERTAIN` claim would be listed only
  where the user needs to see why it was dismissed.
- Requirements 1 to 6 hold (`src/material.rs:26-30,47-56,73-91`; `src/main.rs:33-46,84,89-94,100-102`),
  the material seam is clean (`src/hittable.rs:15`; `src/sphere.rs:17,49`; `src/main.rs:35,57-76`),
  the tests are within REPO-RULES §3a (A1 added 3, A2 added 2, A3 added 2), and
  `docs/requirements.md` and `README.md` are accurate at `829acaa`.
- Out-of-scope and deferred, not plan-a work: requirement 7 face side and the `cross` comment belong
  to the geometry plan and the release (`docs-pass.md`); the zero-seed coercion and the always-zero
  camera origin pre-date this plan and are harmless.
- Low-severity optional cleanup, not required for the plan's requirements: the recomputed incident
  cosine and the defensive `.abs()` in `src/material.rs`, and the duplicate test fixture. No
  user-owned decision is required.
- One clear defect, the workspace repository map `AGENT-INSTRUCTIONS/LOCAL/project.md:5` omitting
  glass, was corrected by the orchestrator after the survey and recorded under `Stale docs`.
- No product code, test, documentation, dependency or configuration file changed in this phase;
  `phases/` holds no product edit, HEAD is `829acaa`, and `git diff --check` passes.
- Rendered-image evidence: `/tmp/opencode/z1-render.png` (from `z1-render.ppm`, 200x100 at 16
  samples) shows requirements 1 to 6 in the fixed scene.
- The user accepted the survey findings and the rendered image on 2026-12-06; acceptance is recorded
  at the end of the note. The plan is not archived or closed here; closure belongs to the release
  after the user's explicit authorization.
