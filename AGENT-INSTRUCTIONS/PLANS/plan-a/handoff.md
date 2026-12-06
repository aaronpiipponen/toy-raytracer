# Orchestrator handoff

## Next action

Wait for the A3r implementer (`phase_subagent`, phase `A3r`) to return its verification receipt, then
run the `REVIEW AND ADVANCE` advancer for A3r. That advancer must record A3 as satisfied by A3r
(never run A3 again, so the determinism test is added once) and detail Z1.

## Current state

A1 (`146f97a`), A2r (`58c23a4`) and A2 (`01abb33`) are done. The A3/Z1 overlap is resolved by
`AGENT-INSTRUCTIONS/PLANS/shared/plan-a-A3+plan-c-Z1.md`; A3r is active, detailed in
`phases/A3r-samples-per-pixel-resolution.md` and has passed the orchestrator acceptance check. Its
implementer is running. A3 stays `planned` only until A3r is advanced. The release merge (not this
plan) resolves `src/main.rs` to the shared design. `docs-pass.md` holds one release-pass item.

## Learned rules
