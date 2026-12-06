# Orchestrator handoff

## Next action

Wait for the user's decision on the closing-survey acceptance question. On acceptance: apply the two
approved one-line cleanups (F1 sky test, F2 stale allow) as a small remediation, add the latent README
and gates.md items to `docs-pass.md`, compress Z1 into `done/`, flip its row to `done`, and hand the
plan to the release. Do not archive the plan.

## Current state

A1 (`146f97a`), A2r (`58c23a4`), A2 (`01abb33`) and A3r (`c48ec90`) are done and frozen. Z1's binding
survey is complete: four area scouts and one cross-check ran, and the note is at
`AGENT-INSTRUCTIONS/PLANS/plan-a/findings/closing-survey-2026-12-06.md`. The final render is at
`/tmp/opencode/survey-final.png`. The plan awaits the user's acceptance of the findings and image.
`docs-pass.md` holds the one existing `src/vec3.rs:21` item. The release merge applies
`PLANS/shared/plan-a-A2+plan-b-B2.md` and `PLANS/shared/plan-a-A3+plan-c-Z1.md`.

## Learned rules
