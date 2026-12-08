# Orchestrator handoff

## Next action

Start A1's implementer with `phase_subagent` (`phase: A1`). The orchestrator acceptance check on
`phases/A1-diffuse-and-metal-materials.md` passed (two small slips fixed: the held-edit skill name,
and "sharp" -> "clear" for a fuzz-0.3 reflection).

## Current state

The plan is scoped on branch `plan-a` at base `e180476`; no code is implemented. A1 is `active` and
detailed in `phases/A1-diffuse-and-metal-materials.md`. A2 is planned but must wait for the
coordinator resolution of the face-side shape shared with the geometry plan (plan-b). `docs-pass.md`
holds one item for the release. The plan's user-test phase is part of this run; no shadow session
starts.

## Learned rules

- Autonomous mode is enabled for the routine serial loop: settle only small, easily undoable,
  behavior-neutral choices and record each in `autonomous-decisions.md`; ask the user only for
  product decisions, acceptance and closure.
- Never start a shadow session.
- The user-test phase is part of the run: start the user-story writer when reached and wait for its
  completion message; the user runs `/user-test`.
