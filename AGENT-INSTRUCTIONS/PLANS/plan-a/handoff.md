# Orchestrator handoff

## Next action

Run Z1 (closing survey + user acceptance) directly. Step 1: four parallel read-only `ops-scout`
area passes, saving each return under `/tmp/opencode/z1-area-<n>.md`. Step 2: one cross-check
`ops-scout`. Step 3: write `AGENT-INSTRUCTIONS/PLANS/plan-a/findings/closing-survey-2026-12-06.md`.
Step 4: report findings (fix nothing). Step 5: render the 16-sample scene, show it to the user, and
ask for acceptance. Do not close or archive the plan.

## Current state

All implementation phases are done: A1, A2, A3 (final product head `829acaa`, 11 tests pass, fast
gate and rendered-image gate pass). Z1 is active and detailed at
`phases/Z1-closing-survey-and-user-acceptance.md`. The plan's tests are green; the scene shows a
matte red centre sphere, matte ground, metal sphere right and glass sphere left, at 16 samples.
`docs-pass.md` holds one release item (`src/vec3.rs:21` plan comment); the release also adapts
`Dielectric` to `front_face` later.

## Learned rules
