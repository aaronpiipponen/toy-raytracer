# Orchestrator handoff

## Next action

Run `REVIEW AND ADVANCE` for Z1 with the user's acceptance (accepted 2026-12-06). It should
compress Z1 into `done/Z1-closing-survey-and-user-acceptance.md` and flip its row to `done`, then
stop. Do not archive or close the plan; closure belongs to the release.

## Current state

All phases implemented and verified at product head `829acaa` (11 tests, fast gate, rendered image).
The closing survey is accepted: four area scouts plus a cross-check (28 confirmed, 0 rejected, 0
uncertain), note at `findings/closing-survey-2026-12-06.md` with the acceptance recorded. The only
clear defect (repository map omitted glass) was corrected in
`AGENT-INSTRUCTIONS/LOCAL/project.md:5`; worktree clean, `git diff --check` passes. Rendered image at
`/tmp/opencode/z1-render.png`. `docs-pass.md` holds one release item (`src/vec3.rs:21` plan
comment); the release also adapts `Dielectric` to `front_face` later.

## Learned rules
