# Orchestrator handoff

## Next action

Spawn a fresh `phase-advancer` for `REVIEW AND ADVANCE` on Z1 with the user's acceptance: compress
`phases/Z1-closing-survey.md` into `done/Z1-closing-survey.md` (frozen contract only) and flip the
Z1 row to `done`. Do not archive the plan; the release closes it.

## Current state

C1 and C3 done. Z1 survey executed on `e000d66` and recorded in
`findings/Z1-closing-survey-2026-12-06.md`; no product defect found. The user accepted the survey and
the rendered result on 2026-12-06. `docs-pass.md` holds two release items (the `gates.md` fallback
sentence and the shared `project.md` map). After Z1 is compressed and flipped, the plan is complete
and ready for the release.

## Learned rules

- This run is autonomous: settle only small, easily undoable, behavior-neutral choices myself and
  record each in `autonomous-decisions.md`; product decisions, user tests and plan closure go to the
  user in one line with a recommendation.
- The closing survey's dated note is written by the orchestrator from ops-scout returns; no
  implementer writes it, and findings are reported, not fixed inside that phase. Stale plan statements
  may still be corrected by the orchestrator under its own rule.
- `/tmp/opencode` holds artifacts from earlier unrelated runs; never trust or reuse them, and use
  unique output paths, cleaning scratch files afterwards.
