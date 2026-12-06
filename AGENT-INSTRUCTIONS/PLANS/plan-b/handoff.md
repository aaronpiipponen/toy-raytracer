# Orchestrator handoff

## Next action

Await the `REVIEW AND ADVANCE` verdict on B3 (implementer head `c666275`, base `8229a30`). On
advance, if the advancer details Z1 (closing survey), run the orchestrator acceptance check on the Z1
phase document, then run the survey per the binding method: one read-only `ops-scout` per area in
parallel, one independent cross-checking `ops-scout`, then I write the dated note in `findings/` and
present findings plus the rendered result to the user for acceptance. Z1 does not use a
phase-implementer.

## Current state

B1 and B2 are done. B3 is implemented (head `c666275`) and reviewed clean; the advancer is reviewing
and advancing it. B3's implementer corrected a real phase-snippet defect: the literal `near >= far`
box test culls the flat triangle box, so the implemented `near > far` keeps the image
byte-identical with no epsilon. Z1 remains planned. `AGENT-INSTRUCTIONS/LOCAL/project.md` now names
`aabb.rs`; the user may want `/workflow-reload` afterwards, never a blocker.

## Learned rules

- Autonomous mode is on for this run; routine, easily undone decisions are the orchestrator's and go
  in `autonomous-decisions.md`.
- Correct a stale `full-plan.md` statement directly instead of listing it.
- The local repository map edit means the user may want `/workflow-reload`; mention at handover,
  never a blocker.
- Z1 is an orchestrator-run survey, not an implementer phase; no `phase_subagent` for it.
