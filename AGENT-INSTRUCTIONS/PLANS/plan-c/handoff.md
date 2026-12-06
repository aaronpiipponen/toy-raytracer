# Orchestrator handoff

## Next action

Collect the four `ops-scout` area returns for Z1, then dispatch ONE independent cross-check
`ops-scout` over all findings, then write the dated survey note myself and present it to the user
for acceptance.

## Current state

C1 and C3 are done and frozen under `done/`. Z1 (`phases/Z1-closing-survey.md`) is active and is a
read-only survey unit run by the orchestrator, not a phase-implementer. HEAD is `e000d66` on branch
`plan-c`. Four area scouts are reading: PNG writer; command line and settings; render loop, sampling
and progress; docs and plan records. Acceptance evidence already observed on `e000d66`:
`cargo run --release --quiet -- --output /tmp/opencode/z1-accept.png` exited 0 with empty stdout, one
updating stderr row line ending in one newline, a 400x200 PNG opened showing the sphere and sky;
`--format ppm` exited 0 with `P3`; `--width 1` exited 2 with the usage line and no file. Findings go
to the user, never fixed inside Z1. `docs-pass.md` holds the `gates.md` release item;
`autonomous-decisions.md` holds the `--format`-wins decision.

## Learned rules

- This run is autonomous: settle only small, easily undoable, behavior-neutral choices myself and
  record each in `autonomous-decisions.md`; product decisions, user tests and plan closure go to the
  user in one line with a recommendation.
- The closing survey's dated note is written by the orchestrator from ops-scout returns; no
  implementer writes it, and findings are reported, not fixed inside that phase.
- `/tmp/opencode` holds artifacts from earlier unrelated runs; never trust or reuse them, and use
  unique output paths, cleaning them afterwards.
