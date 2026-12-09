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

## 2026-12-09 - Cleanup rows

`full-plan.md` has no `UT` row, so this plan starts no user-story writer and runs no user test.
Cleanup is `SV` then `REL`, with a remediation row only if the survey finds work.
