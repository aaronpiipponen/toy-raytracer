# Orchestrator handoff

## Next action

Spawn the C1 implementer with `phase_subagent` (phase id `C1`) and run the loop through
C3 and Z1 to the closing survey.

## Current state

The plan is scoped. C1 (`phases/C1-png-writer-and-command-line.md`) passed the orchestrator
acceptance check: it matches requirements 11 and 12, keeps PPM reachable, stays inside the
no-dependency and reproducibility invariants, adds no record machinery, and uses 2 changed
plus 3 new test functions within the §3a cap. The implementer has not started. C2 is
`not applicable` (folded into C1). `docs-pass.md` holds one release item and
`autonomous-decisions.md` records the format-precedence decision C1 relies on.

## Learned rules
