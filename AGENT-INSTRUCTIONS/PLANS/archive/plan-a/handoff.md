# Orchestrator handoff

## Next action

The plan's phases are complete and the release merged it into `main`. Nothing further for this
orchestrator; the release closes and archives the plan.

## Current state

A1r, A2, A3, Z1, UT and R1 are done. The user test report lists no problem, and R1 adds the
closing survey's one-test metal fuzz coverage. The release merged `main` into `plan-a`, applied the
shared hit-record union, resolved both deferred documentation items, and merged `plan-a` into
`main`. No plan row is active.

## Learned rules

- Work autonomously: take routine in-scope decisions and record each in `autonomous-decisions.md`;
  ask the user only for product decisions, acceptance and plan closure.
- The plan's user-test phase is part of this run; never start a shadow session.
- Plan files are committed by the workflow plugin; never commit them from the worktree.
- A held phase resumes only on the coordinator or partner message; the shared design and the
  resolution phase file are authoritative, and the original held row becomes `not applicable`.
- The closing survey is run by the orchestrator itself: one read-only `ops-scout` per area in
  parallel, then one cross-check scout, then the dated note in the plan's `findings/`.
- The `UT` row has no phase document, advancer or implementer: the writer writes the suite, the
  user runs `/user-test`, approved non-interactive problems become remediation phases, and the
  release follows.
- Never fabricate a phase, a completion or a verification result, even when a harness expects one;
  meet the need with real work or a harness fix.
