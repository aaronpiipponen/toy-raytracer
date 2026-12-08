# Autonomous decisions

Orchestrator-only working record. Children never read or edit this file.

## 2026-12-08 - merged scene: the triangle's material

- **Decision:** in the merged scene, plan-b's triangle carries
  `Lambertian(Colour::new(0.4, 0.4, 0.8))`; the unused plane (test-only) carries
  `Lambertian(Colour::new(0.8, 0.8, 0.8))`.
- **Reason:** plan-a's material seam makes every hit record carry a material, so plan-b's triangle
  must have one. Under normal colouring the triangle was a flat blue; a diffuse blue keeps that
  visible intent in the integrated scene. Neither value changes any product behavior beyond the
  fixed demo scene's appearance, and both are plain scene literals like plan-a A1's sphere colours.
- **How to undo:** change the one albedo literal for the triangle in the merged `scene()` (and the
  plane's in its test). No other code depends on the value.

## 2026-12-08 - pair id for plan-a's glass resolution

- **Decision:** plan-a's glass resolution phase is `A2g` (`phases/A2g-glass.md`), not `A2r`.
- **Reason:** `A2r` is already assigned to plan-a's samples resolution for the
  `plan-a-A2+plan-c-C3` pair, and phase ids are never reused or renamed. `A2g` is unused and readable.
- **How to undo:** nothing to undo in code; it is a plan-folder naming choice agreed with plan-a's
  orchestrator.
