# Orchestrator handoff

## Next action

Wait for the user's acceptance of the Z1 closing survey (`findings/Z1-closing-survey-2026-12-06.md`)
and the rendered image. On acceptance, flip the Z1 row to `done` and compress the phase file into
`done/Z1-closing-survey.md`; do not archive the plan (the release closes it).

## Current state

C1 and C3 done. Z1 survey executed on `e000d66` by the orchestrator: four area scouts plus one
cross-check, dated note written, no product defect found. One plan-record slip (C1 scoped status
said `active`) was corrected in `full-plan.md`. `docs-pass.md` now holds two release items: the
`gates.md` fallback sentence (replace with the real PPM command) and the shared `project.md` map
(omits `src/png.rs`). Acceptance evidence: 400x200 PNG at `/tmp/opencode/z1-accept.png` opened and
showing the sphere and sky, PPM `P3`, `--width 1` exit 2 with usage line, no file. Awaiting the
user's acceptance, which is the one gate only the user owns.

## Learned rules

- This run is autonomous: settle only small, easily undoable, behavior-neutral choices myself and
  record each in `autonomous-decisions.md`; product decisions, user tests and plan closure go to the
  user in one line with a recommendation.
- The closing survey's dated note is written by the orchestrator from ops-scout returns; no
  implementer writes it, and findings are reported, not fixed inside that phase. Stale plan statements
  may still be corrected by the orchestrator under its own rule.
- `/tmp/opencode` holds artifacts from earlier unrelated runs; never trust or reuse them, and use
  unique output paths, cleaning scratch files afterwards.
