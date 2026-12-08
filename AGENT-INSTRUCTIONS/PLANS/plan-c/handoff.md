# Orchestrator handoff

## Next action

Wait for the user to run `/user-test` and approve its merged report. The suite is ready under
`AGENT-INSTRUCTIONS/PLANS/plan-c/user-stories/`; the tester CLI allowlist in
`AGENT-INSTRUCTIONS/LOCAL/user-test.json` carries the exact story commands.

## Current state

C1, C3r and Z1 are done; C2 and C3 are `not applicable`. The user accepted the closing survey on
2026-12-08; the accepted doc housekeeping is applied (`project.md` names `png.rs`, `docs-pass.md`
states the release deletes only the `gates.md` fallback sentence). The user-story suite has 8 stories
(16 A/B files) in 3 epics, and every cargo command uses `~/.cargo/bin/cargo` because cargo is not on
the testers' PATH. `UT` is the remaining row and is `ready`; the user runs `/user-test`. Release-side
plan-c resolutions stay the centre-pixel test deletion and the gamma-2 wording on `to_byte`'s doc
comment.

## Learned rules

- The user enabled autonomous mode for this run: settle small, easily undoable, behavior-neutral
  choices and record each in `autonomous-decisions.md`; ask only for product decisions, acceptance
  and plan closure. Work through the whole plan without routine confirmation.
- The user-test phase is part of this run: start the `user-story-writer`, wait for its completion,
  then tell the user to run `/user-test`. Never start a shadow session. The user's approved
  non-interactive problems get remediation phases; an approved UI-interactive problem is the user's
  shadow-session work.
- `AGENT-INSTRUCTIONS/LOCAL/gates.md` and `AGENT-INSTRUCTIONS/LOCAL/project.md` are shared by every
  worktree; doc edits there are user-owned.
- Coordinator hold: the C3 overlap with plan-a A2 was settled by
  `PLANS/shared/plan-a-A2+plan-c-C3.md`; C3r delivered C3's scope.
