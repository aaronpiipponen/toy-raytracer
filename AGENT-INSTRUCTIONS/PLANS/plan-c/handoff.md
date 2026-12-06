# Orchestrator handoff

## Next action

Spawn a fresh `phase-advancer` in `REVIEW AND ADVANCE` mode for Z1r (compress it, flip its row,
promote Z1). Then finish Z1: write the survey findings into the existing note from the saved
returns, render evidence is already at `/tmp/opencode/survey-final.png`, and put the note and image
to the user for acceptance.

## Current state

C1 (`done/`, head `55517b0`) and C3 (`done/`, head `9167690`) are complete. The pair
`plan-a-A3+plan-c-Z1` is settled (`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`,
plan-c leads) and the channel is closed; plan-a has its RESOLVED message. Z1r is executed: the
note `findings/closing-survey-2026-12-06.md` exists with the surveyed head and the
`Release merge resolution` section; no product change. Saved survey returns are in
`/tmp/opencode/plan-c-survey-returns.md`, cross-check in
`/tmp/opencode/plan-c-survey-crosscheck.md`; cross-check found no product defect, only minor
test-proof and documentation gaps (CRC/Adler test oracle duplication, usage-line and empty-stdout
assertions, default `render.png` untested, multi-block PNG path and chunk order not exercised, C3
done-contract first-row percentage wording, `docs-pass.md` PPM-sentence ambiguity). The evidence
render `/tmp/opencode/survey-final.png` is 400x200, empty stdout, `100%` stderr line.

## Learned rules
