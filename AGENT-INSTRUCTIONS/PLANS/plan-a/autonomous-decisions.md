# Autonomous decisions

Orchestrator-only working record for decisions taken under the user-granted autonomous mode.
Product decisions, acceptance and plan closure are not recorded here; those stay with the user.

## 2026-12-09 - A1 acceptance check

1. Fixed two small slips in `phases/A1-diffuse-and-metal-materials.md` before implementation:
   the repository-map step named a non-existent `agent-instructions` skill (the workspace skill is
   `my-workflow`), and the phase had no explicit ban on staging the ignored `AGENT-INSTRUCTIONS/`
   tree in a project commit. Both are wording/guardrail fixes, not scope changes.
2. A1's design, tests (3 new functions, 1 deleted, within the §3a cap) and simplicity statement pass
   the `REPO-RULES.md` §0, §0b and §3a check as written.

## 2026-12-09 - A2 face-side shape without a coordinator

The plan's design rule defers A2's shared face-side shape to a coordinator resolution with plan-b's
B1 (which turns `HitRecord.normal` ray-facing and adds `front_face`). This run has no coordinator and
no other plan running, so no resolution can arrive. Decision: detail A2 against the current record as
the binding design rule already states - glass tells entering from leaving by the outward normal on
the record and the ray's direction, and adds no face flag of its own. Pulling B1's `front_face` into
plan-a would violate A2's own MUST NOT and plan-a's scope. When plan-b lands, the release reconciles
A2's entering test with B1's ray-facing normal plus `front_face` (the same outside-hit case is
unchanged; only an inside hit differs, and there the merge uses `front_face`). Plan-b's branch is not
touched here.

## 2026-12-09 - Cleanup rows

`full-plan.md` has no `UT` row, so this plan starts no user-story writer and runs no user test.
Cleanup is `SV` then `REL`, with a remediation row only if the survey finds work.
