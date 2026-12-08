# Orchestrator handoff

## Next action

Start C3's implementer with `phase_subagent` and phase id `C3`. C3 is held (`HOLD ARMED`, pair
`plan-a-A2+plan-c-C3`); the call is expected to be refused with `COORDINATOR HOLD`, which records the
stop. Then follow the coordinator message and start nothing else.

## Current state

C1 is done at commit `398b7a3`; its frozen contract is `phases/done/C1-png-writer-and-command-line.md`.
C3 is detailed at `phases/C3-progress-line.md`, gate level raised to standard (it changes runtime
output), and passed the orchestrator acceptance check. C3 is held against plan-a phase A2 on the
shared `src/main.rs` `render`/`to_byte` seam; plan-a leads the settlement. Z1 and UT remain planned.
`docs-pass.md` holds the `gates.md` fallback deferral; `autonomous-decisions.md` records the
`--format` precedence.

## Learned rules

- The user enabled autonomous mode for this run: settle small, easily undoable, behavior-neutral
  choices and record each in `autonomous-decisions.md`; ask only for product decisions, acceptance
  and plan closure. Work through the whole plan without routine confirmation.
- The user-test phase is part of this run: at UT, start the `user-story-writer` and wait for its
  completion; the user runs `/user-test`. Never start a shadow session.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` is shared by every worktree; its stale fallback sentence is a
  release item in `docs-pass.md`, not a phase edit.
- Coordinator hold: C3 is held against plan-a A2. Start nothing else while held, never retry or route
  around it. A resolution/re-detail advancer may still work on the held phase. A hold grants no
  decision authority.
