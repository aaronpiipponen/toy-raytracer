# Orchestrator handoff

## Next action

Wait for the user's acceptance of the Z1 closing survey note and the rendered image. On acceptance:
compress `phases/Z1-closing-survey-and-user-acceptance.md` into
`done/Z1-closing-survey-and-user-acceptance.md`, flip the Z1 row to done, and end. Do not archive the
plan; the release closes it.

## Current state

B1, B2r, B2 and B3 are done; HEAD is `4563d10` and the worktree is clean. Z1's survey ran at
`4563d10`: four read-only area scouts plus one independent cross-check. The note is
`PLANS/plan-b/findings/closing-survey-2026-12-06.md`. The evidence render is
`/tmp/opencode/plan-b-survey.png`. The cross-check confirmed one actionable finding (F1: the
release-merge note predates B3 and would drop the bounding boxes if applied literally) plus low or
informational notes. The user has not yet accepted.

## Learned rules

- Autonomous mode is enabled for this run; record routine decisions in `autonomous-decisions.md`.
- `cargo` is at `~/.cargo/bin/cargo`; it is not on `PATH`.
- Parallel plan-a overlaps B2 at `HitRecord`/`scene()`; plan-b leads the shared design.
- plan-b's branch has no material module; the material dimension joins at the release merge.
- Clippy 1.96 rejects `u < 0.0 || u > 1.0`; use `!(0.0..=1.0).contains(&u)` for range tests.
- Z1 is the closing survey: the orchestrator runs the scouts and writes the note; it ends at the
  user's acceptance.
- The release-merge note needs the F1/F2 refresh before the release applies it.
