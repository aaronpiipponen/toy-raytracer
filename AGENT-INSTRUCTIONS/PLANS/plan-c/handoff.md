# Orchestrator handoff

## Next action

After the resolution advancer returns, run the acceptance check on both resolution phase files
(`plan-c/phases/Z1r-*` and `plan-a/phases/A3r-*`), call `channel_close` naming plan-a's file once
both pass, then run plan-c's resolution phase and resume the Z1 survey and its user acceptance.

## Current state

C1 (`done/`, head `55517b0`) and C3 (`done/`, head `9167690`) are complete. Z1 is detailed and was
held because it overlaps plan-a's A3 on `render`/`to_byte` in `src/main.rs`. The pair
`plan-a-A3+plan-c-Z1` is settled: both orchestrators agreed the shared design in
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md` (plan-c leads). The four Z1 area surveys
and the cross-check are saved in `/tmp/opencode/plan-c-survey-returns.md` and
`/tmp/opencode/plan-c-survey-crosscheck.md`; cross-check found no product defect, only minor
test-proof/doc gaps. The evidence render is `/tmp/opencode/survey-final.png`. Z1's survey note is
not written yet.

## Learned rules
