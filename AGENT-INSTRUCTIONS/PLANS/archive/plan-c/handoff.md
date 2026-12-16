# Orchestrator handoff

## Next action

Plan work is complete. REL is a separate release session - never run it from the
orchestrator. The driver starts the release when ready.

## Current state

C1, C3 and SV done; REL `ready`. Survey accepted by the user 2026-12-16, no remediation
phase. Commits `899b592`, `29889c7` on `plan-c`. Release items: rewrite the `gates.md`
fallback sentence as an explicit `--format ppm` command, clear `docs-pass.md`, rerun
fast and rendered-image gates on the merged result. No UT row; C2 `not applicable`.

## Learned rules
