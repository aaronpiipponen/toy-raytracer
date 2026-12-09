# Orchestrator handoff

## Next action

None: the release merged the plan into `main` and archived it on 2026-12-09.

## Current state

A1, A2, A3 and SV are `done`; only `REL` remains `ready`. The accepted survey is
`findings/2026-12-09-closing-survey.md`. Release inputs: the branch commits `e180476..3b9d8ff`, the
two merge carry-overs in `full-plan.md` (plan-b's material-less `HitRecord::new`/two-argument
`Sphere::new`, and verifying the merged glass leaving normal directly), `docs-pass.md`'s
`src/vec3.rs:21` item, and the accepted image at `/tmp/opencode/plan-a-final.png`. No `UT` row exists.

## Learned rules

- A phase's repository-map step must name the `my-workflow` skill (the workspace's held-edit skill),
  never an `agent-instructions` skill.
- Commits in this worktree touch only `src/`: `AGENT-INSTRUCTIONS/` is ignored and belongs to the
  workflow.
- Do not tell an implementer to import the `Material` trait in `main.rs`: calling a `dyn Material`
  method needs no trait import and `clippy -D warnings` rejects it as unused.
- With no coordinator, plan-level "settle through the coordinator" preconditions are decided by the
  orchestrator and recorded in `autonomous-decisions.md`; a waiting advancer is resumed with that
  decision rather than left blocked. Stale plan wording is then corrected in place.
- Survey evidence: a receipt's rendered-image evidence is revision-bound only if produced at the
  tested head; a stale scratch-tree render does not count and the survey reruns it.
- A release carry-over must name every affected seam, not only the obvious one: the face-side merge
  also moves the material into the new `HitRecord` constructor, and sign-invariant reflection means
  the glass tests alone cannot prove the leaving flip was dropped.
