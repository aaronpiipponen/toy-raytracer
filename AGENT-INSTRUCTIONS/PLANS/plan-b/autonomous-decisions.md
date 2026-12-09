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

## D3 - Accept B3's detailed phase, noting one overbroad sentence (2026-12-09)

- **Decision:** accept `phases/B3-bounding-boxes.md` and start its implementer; do not re-detail it.
- **Reason:** it matches requirement 10, adds `bounding_box` to the existing trait, tests 3 new + 1
  changed (phase maximum), and has no proof machinery. I re-derived the slab math: its
  zero-direction wording is overbroad only in the "origin outside the slab on the positive side with
  infinite `t_max`" case, where `inf > inf` is false so the box is not rejected. That failure only
  skips a cull and still calls `hit`, which is correct, so the rendered image cannot change; it is
  not a product defect and does not justify extra code or a test.
- **Undo:** reword that sentence or add a finite `t_max` if a future phase needs true culling there.

## D4 - Keep B3's image check as the phase acceptance, no user test (2026-12-09)

- **Decision:** accept `cmp` of the pre/post PPM plus the fast gate as sufficient; no user test.
- **Reason:** the observable is objectively checkable and the image must be unchanged.
- **Undo:** replace the acceptance section with a user-executed check if wanted.

