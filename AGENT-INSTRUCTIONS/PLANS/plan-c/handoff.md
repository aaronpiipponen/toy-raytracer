# Orchestrator handoff

## Next action

Run the phase-implementer for C3 (`phase_subagent`). After it returns, check its verification
receipt, then start a fresh `phase-advancer` in `REVIEW AND ADVANCE` mode.

## Current state

C1 is done and compressed to `phases/done/C1-png-writer-and-command-line.md`. C3 (progress line) is
detailed in `phases/C3-progress-line.md` at gate level `standard` (raised from minimal by the
advancer because it adds runtime output) and passed the orchestrator acceptance check against
requirement 13 and REPO-RULES §0/§0b/§3a. It takes a baseline `/tmp/opencode/progress-base.png`
at its base revision before editing, then proves stdout empty, progress on stderr, and `cmp`-equal
image bytes. No code for C3 is implemented yet. `docs-pass.md` holds one release deferral;
`autonomous-decisions.md` records the format-precedence decision.

## Learned rules
