# Orchestrator handoff

## Next action

Run the `REVIEW AND ADVANCE` advancer for A2r (tested head `58c23a4`). It must reconcile A2r's false
"image byte-identical" claim in the frozen contract, then detail A2 (glass) from current code against
the shared design.

## Current state

A1 is done at `146f97a`; A2r is implemented at `58c23a4` with a complete receipt and is awaiting
review/advance. The A2/B2 overlap is resolved by `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A2+plan-b-B2.md`.
A3 is held against plan-c (plan-c leads); at A3's implementer start, make the `phase_subagent` call,
accept the refusal and stop. `docs-pass.md` holds one release-pass item.

## Learned rules
