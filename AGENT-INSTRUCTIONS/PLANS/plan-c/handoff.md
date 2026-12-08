# Orchestrator handoff

## Next action

Wait for the `user-story-writer` to finish the UT suite under
`AGENT-INSTRUCTIONS/PLANS/plan-c/user-stories/`, then tell the user the suite is ready and that
`/user-test` is theirs to run.

## Current state

C1 and C3r are done; C2 and C3 are `not applicable`; Z1 (closing survey) is done and its note
`findings/closing-survey-2026-12-08.md` was accepted by the user on 2026-12-08. The survey's accepted
doc housekeeping is applied: `AGENT-INSTRUCTIONS/LOCAL/project.md` names `png.rs`, and `docs-pass.md`
states the release deletes only the `gates.md` fallback sentence. Test coverage gaps and the test-side
checksum duplication are accepted as they stand. `UT` is the remaining row and is `ready`; the
user-story-writer is running. Release-side plan-c resolutions stay the centre-pixel test deletion and
the gamma-2 wording on `to_byte`'s doc comment.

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
