# Orchestrator handoff

## Next action

Make the `phase_subagent` call for held phase A3, then follow the coordinator hold: start nothing
else, wait for plan-c (leader) to send `RESOLVED` naming the A3r resolution phase, run the acceptance
check on it and continue.

## Current state

A1 (`146f97a`), A2r (`58c23a4`) and A2 (`01abb33`) are done and frozen. A3 is active, detailed in
`phases/A3-samples-per-pixel.md` and has passed the orchestrator acceptance check; its implementer
start is held against plan-c's output work (plan-c leads). `docs-pass.md` holds one release-pass item.
The advancer noted for Z1 detailing that its TODOs name `ops-scout`; reconcile the scout agent name at
that point.

## Learned rules
