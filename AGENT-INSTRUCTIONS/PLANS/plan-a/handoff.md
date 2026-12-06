# Orchestrator handoff

## Next action

Run the `REVIEW AND ADVANCE` advancer for A3r (tested head `c48ec90`). It must record the held A3 row
as satisfied by A3r, then detail Z1 (the closing survey) from current code.

## Current state

A1 (`146f97a`), A2r (`58c23a4`), A2 (`01abb33`) and A3r (`c48ec90`) are implemented; A3r awaits
review/advance. A3 is still `planned` only until the advancer records it satisfied by A3r. The A3/Z1
overlap shared design is `AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`; the release merge,
not this plan, resolves `src/main.rs` to that design. `docs-pass.md` holds one release-pass item.

## Learned rules
