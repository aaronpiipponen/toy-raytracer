# Autonomous decisions

Decisions settled by the orchestrator under the user's autonomous-mode permission for this run.
Each is a small, easily undoable, behavior-neutral choice inside the approved plan scope.

## D1 - Accept B2's detailed phase as written (2026-12-09)

- **Decision:** accept `phases/B2-planes-and-triangles.md` without change and start its implementer.
- **Reason:** it matches requirements 8-9, follows the `HitRecord::new` invariant, adds 3 tests (the
  phase maximum), carries no receipt/proof machinery, and its acceptance pixel was checked against
  the camera geometry.
- **Undo:** re-detail or revert the phase file; no product code depends on this yet.

## D2 - Use the rendered-image pixel as B2's acceptance, not a user test (2026-12-09)

- **Decision:** B2's acceptance runs as an agent-read PPM pixel check; no user test.
- **Reason:** the observable is objectively checkable through the CLI and does not need user
  judgment.
- **Undo:** replace the acceptance section with a user-executed check if wanted.
