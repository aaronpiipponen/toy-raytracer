# Autonomous decisions

Orchestrator-only working record. Each entry names the decision, its reason and how to undo it.

## 2026-12-06 - Shared record split with plan-a (pair plan-a-A2+plan-b-B2)

- **Decision:** the merged hit record carries B1's face side and (u, v) plus A1's material; plan-a's
  A2r adopts B1's face-side contract on its branch, and plan-b keeps the six-argument constructor and
  leaves the material parameter to the release merge.
- **Reason:** plan-b's branch has no `Material` module, and copying A1's module into plan-b would
  duplicate another plan's work and break the plan boundary. The shared design records the merge.
- **Undo:** plan-a and plan-b can re-open the pair through the coordinator; the shared design file is
  `PLANS/shared/plan-a-A2+plan-b-B2.md`.

## 2026-12-06 - Scene triangle material at the merge

- **Decision:** at the release merge the fixed-scene triangle gets `Lambertian` with albedo
  `(0.2, 0.6, 0.3)` (a dull green).
- **Reason:** requirement 1 gives every object a material, so the merged triangle must have one; a
  neutral green distinguishes it from the spheres and the sky.
- **Undo:** change the one `Lambertian::new(Colour::new(...))` argument in the merged `scene()`.
